use rusqlite::{params, Connection};
use serde::Serialize;

type Result<T> = std::result::Result<T, String>;

#[derive(Serialize)]
pub struct Collection {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub archived_at: Option<i64>,
}

#[derive(Serialize)]
pub struct FocusItem {
    pub id: i64,
    pub collection_id: Option<i64>,
    pub title: String,
    pub archived_at: Option<i64>,
    pub last_started_at: Option<i64>,
    pub completed_secs: i64,
}

fn sql<T>(result: rusqlite::Result<T>) -> Result<T> {
    result.map_err(|error| error.to_string())
}

fn name(value: &str) -> Result<&str> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 80 {
        return Err("Names must contain 1–80 characters.".into());
    }
    Ok(value)
}

pub fn collections(conn: &Connection) -> Result<Vec<Collection>> {
    let mut statement = sql(
        conn.prepare("SELECT id, parent_id, name, archived_at FROM collections ORDER BY name, id")
    )?;
    let rows = sql(statement.query_map([], |row| {
        Ok(Collection {
            id: row.get(0)?,
            parent_id: row.get(1)?,
            name: row.get(2)?,
            archived_at: row.get(3)?,
        })
    }))?;
    sql(rows.collect())
}

pub fn active_collection(conn: &Connection, id: Option<i64>) -> Result<()> {
    if let Some(id) = id {
        sql(conn.query_row(
            "SELECT id FROM collections WHERE id = ? AND archived_at IS NULL",
            [id],
            |_| Ok(()),
        ))
        .map_err(|_| "The destination collection is unavailable.".to_string())?;
    }
    Ok(())
}

pub fn save_collection(
    conn: &Connection,
    id: Option<i64>,
    parent_id: Option<i64>,
    value: &str,
) -> Result<i64> {
    let name = name(value)?;
    let tx = sql(conn.unchecked_transaction())?;
    active_collection(&tx, parent_id)?;
    if id.is_some() {
        active_collection(&tx, id)?;
    }
    let (depth, cycle, height): (i64, bool, i64) = sql(tx.query_row(
        "WITH RECURSIVE ancestors(id, parent_id) AS (
             SELECT id, parent_id FROM collections WHERE id = ?2
             UNION ALL
             SELECT c.id, c.parent_id FROM collections c JOIN ancestors a ON a.parent_id = c.id
         ), subtree(id, depth) AS (
             SELECT ?1, 1
             UNION ALL
             SELECT c.id, s.depth + 1 FROM collections c JOIN subtree s ON c.parent_id = s.id
         )
         SELECT (SELECT COUNT(*) FROM ancestors),
                EXISTS(SELECT 1 FROM ancestors WHERE id = ?1),
                (SELECT MAX(depth) FROM subtree)",
        params![id, parent_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ))?;
    if cycle || depth + height > 3 {
        return Err("Choose a destination outside the subtree and within three levels.".into());
    }
    let id = if let Some(id) = id {
        sql(tx.execute(
            "UPDATE collections SET name = ?, parent_id = ? WHERE id = ?",
            params![name, parent_id, id],
        ))?;
        id
    } else {
        sql(tx.execute(
            "INSERT INTO collections (name, parent_id) VALUES (?, ?)",
            params![name, parent_id],
        ))?;
        tx.last_insert_rowid()
    };
    sql(tx.commit())?;
    Ok(id)
}

pub fn rename_collection(conn: &Connection, id: i64, value: &str) -> Result<()> {
    active_collection(conn, Some(id))?;
    sql(conn.execute(
        "UPDATE collections SET name = ?1 WHERE id = ?2",
        params![name(value)?, id],
    ))?;
    Ok(())
}

pub fn focus_items(
    conn: &Connection,
    collection_id: Option<i64>,
    offset: u32,
) -> Result<Vec<FocusItem>> {
    let mut statement = sql(conn.prepare(
        "WITH items AS (
            SELECT f.id, f.collection_id, f.title, f.archived_at, MAX(s.started_at) AS last_started_at,
                   COALESCE(SUM(CASE WHEN s.completed = 1 THEN s.duration_secs END), 0) AS completed_secs
            FROM focus_items f
            LEFT JOIN sessions s ON f.id = s.focus_item_id AND s.round_type = 'work'
            WHERE f.collection_id IS ?1
            GROUP BY f.id
            UNION ALL
            SELECT 0, NULL, '', NULL, MAX(started_at),
                   COALESCE(SUM(CASE WHEN completed = 1 THEN duration_secs END), 0)
            FROM sessions WHERE ?1 IS NULL AND focus_item_id IS NULL AND round_type = 'work'
            HAVING COUNT(*) > 0
         )
         SELECT * FROM items ORDER BY archived_at IS NOT NULL, last_started_at DESC, id DESC
         LIMIT 50 OFFSET ?2",
    ))?;
    let rows = sql(statement.query_map(params![collection_id, offset], |row| {
        Ok(FocusItem {
            id: row.get(0)?,
            collection_id: row.get(1)?,
            title: row.get(2)?,
            archived_at: row.get(3)?,
            last_started_at: row.get(4)?,
            completed_secs: row.get(5)?,
        })
    }))?;
    sql(rows.collect())
}

pub fn save_item(
    conn: &Connection,
    id: Option<i64>,
    collection_id: Option<i64>,
    title: &str,
) -> Result<i64> {
    let title = name(title)?;
    active_collection(conn, collection_id)?;
    if let Some(id) = id {
        active_item(conn, id)?;
        sql(conn.execute(
            "UPDATE focus_items SET title = ?, collection_id = ? WHERE id = ?",
            params![title, collection_id, id],
        ))?;
        Ok(id)
    } else {
        sql(conn.execute(
            "INSERT INTO focus_items (title, collection_id, created_at) VALUES (?, ?, unixepoch())",
            params![title, collection_id],
        ))?;
        Ok(conn.last_insert_rowid())
    }
}

pub fn active_item(conn: &Connection, id: i64) -> Result<()> {
    sql(conn.query_row(
        "SELECT f.id FROM focus_items f LEFT JOIN collections c ON c.id = f.collection_id
         WHERE f.id = ? AND f.archived_at IS NULL AND c.archived_at IS NULL",
        [id],
        |_| Ok(()),
    ))
    .map_err(|_| "The focus item is unavailable.".into())
}

pub fn rename_item(conn: &Connection, id: i64, value: &str) -> Result<()> {
    active_item(conn, id)?;
    sql(conn.execute(
        "UPDATE focus_items SET title = ?1 WHERE id = ?2",
        params![name(value)?, id],
    ))?;
    Ok(())
}

pub fn item_context(conn: &Connection, id: i64) -> Result<(String, Option<i64>)> {
    sql(conn.query_row(
        "SELECT title, collection_id FROM focus_items WHERE id = ?",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    ))
}

pub fn archive_item(conn: &Connection, id: i64, archive: bool, active: Option<i64>) -> Result<()> {
    if archive && active == Some(id) {
        return Err("End the current focus round before archiving this item.".into());
    }
    let collection = sql(conn.query_row(
        "SELECT collection_id FROM focus_items WHERE id = ?",
        [id],
        |row| row.get(0),
    ))?;
    if !archive {
        active_collection(conn, collection)?;
    }
    sql(conn.execute(
        "UPDATE focus_items SET archived_at = CASE WHEN ?2 THEN unixepoch() END WHERE id = ?1",
        params![id, archive],
    ))?;
    Ok(())
}

/// Permanently deletes a focus item and every session recorded for it.
///
/// `sessions.focus_item_id` references `focus_items(id)` without ON DELETE
/// CASCADE, so the child rows are removed explicitly inside the same
/// transaction before the item itself. Deleting the sessions also removes
/// their contribution from every derived statistic — collection totals,
/// per-item drill-downs, streaks and the heatmap all read the `sessions`
/// table, so that history disappears together with the item.
pub fn delete_item(conn: &Connection, id: i64) -> Result<()> {
    let tx = sql(conn.unchecked_transaction())?;
    sql(tx.execute("DELETE FROM sessions WHERE focus_item_id = ?", [id]))?;
    let removed = sql(tx.execute("DELETE FROM focus_items WHERE id = ?", [id]))?;
    if removed == 0 {
        return Err("session not found".into());
    }
    sql(tx.commit())?;
    Ok(())
}

/// True when `item_id` belongs to the collection subtree rooted at `id`.
pub fn collection_contains_item(conn: &Connection, id: i64, item_id: i64) -> Result<bool> {
    sql(conn.query_row(
        &format!(
            "{SUBTREE}
             SELECT EXISTS(
                 SELECT 1 FROM focus_items
                 WHERE id = ?2 AND collection_id IN (SELECT id FROM subtree)
             )"
        ),
        rusqlite::params![id, item_id],
        |row| row.get::<_, i64>(0),
    ))
    .map(|value| value != 0)
}

/// Permanently deletes a collection and its whole subtree, including every
/// focus item and recorded session in it. Statistics, heatmap and streaks read
/// the same `sessions` table, so they disappear together with the collection.
pub fn delete_collection(conn: &Connection, id: i64) -> Result<()> {
    // Collect ids with their depth so children are deleted before parents
    // (the schema references collections(id) without ON DELETE CASCADE).
    let mut rows: Vec<(i64, i64)> = Vec::new();
    {
        let mut stmt = sql(conn.prepare(
            "WITH RECURSIVE subtree(id, depth) AS (
                 SELECT id, 0 FROM collections WHERE id = ?1
                 UNION ALL
                 SELECT c.id, s.depth + 1 FROM collections c JOIN subtree s ON c.parent_id = s.id
             )
             SELECT id, depth FROM subtree",
        ))?;
        let mapped = sql(stmt.query_map([id], |row| Ok((row.get(0)?, row.get(1)?))))?;
        for row in mapped {
            rows.push(sql(row)?);
        }
    }
    if rows.is_empty() {
        return Err("collection not found".into());
    }

    let ids: Vec<i64> = rows.iter().map(|(id, _)| *id).collect();
    let placeholders = std::iter::repeat_n("?", ids.len())
        .collect::<Vec<_>>()
        .join(",");
    let tx = sql(conn.unchecked_transaction())?;
    sql(tx.execute(
        &format!(
            "DELETE FROM sessions WHERE focus_item_id IN (
                 SELECT id FROM focus_items WHERE collection_id IN ({placeholders})
             )"
        ),
        rusqlite::params_from_iter(ids.iter()),
    ))?;
    sql(tx.execute(
        &format!("DELETE FROM focus_items WHERE collection_id IN ({placeholders})"),
        rusqlite::params_from_iter(ids.iter()),
    ))?;
    rows.sort_by_key(|(_, depth)| std::cmp::Reverse(*depth));
    for (collection_id, _) in rows {
        sql(tx.execute("DELETE FROM collections WHERE id = ?", [collection_id]))?;
    }
    sql(tx.commit())?;
    Ok(())
}

const SUBTREE: &str = "WITH RECURSIVE subtree(id) AS (
    SELECT id FROM collections WHERE id = ?1
    UNION ALL SELECT c.id FROM collections c JOIN subtree s ON c.parent_id = s.id
)";

pub fn collection_archive_count(conn: &Connection, id: i64) -> Result<(i64, i64)> {
    sql(conn.query_row(
        &format!("{SUBTREE} SELECT
            (SELECT COUNT(*) FROM collections WHERE id IN subtree AND archived_at IS NULL),
            (SELECT COUNT(*) FROM focus_items WHERE collection_id IN subtree AND archived_at IS NULL)"),
        [id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    ))
}

pub fn archive_collection(
    conn: &Connection,
    id: i64,
    archive: bool,
    active: Option<i64>,
) -> Result<()> {
    let parent = sql(conn.query_row(
        "SELECT parent_id FROM collections WHERE id = ?",
        [id],
        |row| row.get(0),
    ))?;
    if archive {
        let blocked: bool = sql(conn.query_row(
            &format!("{SUBTREE} SELECT EXISTS(SELECT 1 FROM focus_items WHERE id = ?2 AND collection_id IN subtree)"),
            params![id, active],
            |row| row.get(0),
        ))?;
        if blocked {
            return Err("End the current focus round before archiving this collection.".into());
        }
    } else {
        active_collection(conn, parent)?;
    }
    sql(conn.execute(
        &format!("{SUBTREE} UPDATE collections SET archived_at = CASE WHEN ?2 THEN unixepoch() END WHERE id IN subtree"),
        params![id, archive],
    ))?;
    Ok(())
}

pub fn quick_item(conn: &Connection, prefix: &str) -> Result<i64> {
    sql(conn.execute(
        "INSERT INTO focus_items (title, created_at)
         VALUES (?1 || ' · ' || strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime'), unixepoch())",
        [prefix],
    ))?;
    Ok(conn.last_insert_rowid())
}

#[derive(Serialize)]
pub struct FocusRound {
    started_at: i64,
    duration_secs: i64,
    completed: bool,
}

pub fn item_rounds(conn: &Connection, id: i64, offset: u32) -> Result<Vec<FocusRound>> {
    let mut statement = sql(conn.prepare(
        "SELECT started_at, duration_secs, completed FROM sessions
         WHERE focus_item_id IS NULLIF(?1, 0) AND round_type = 'work'
         ORDER BY started_at DESC, id DESC LIMIT 50 OFFSET ?2",
    ))?;
    let rows = sql(statement.query_map(params![id, offset], |row| {
        Ok(FocusRound {
            started_at: row.get(0)?,
            duration_secs: row.get(1)?,
            completed: row.get(2)?,
        })
    }))?;
    sql(rows.collect())
}

#[derive(Serialize)]
pub struct CollectionTotal {
    id: Option<i64>,
    name: Option<String>,
    seconds: i64,
    rounds: i64,
}

#[derive(Serialize)]
pub struct FocusItemTotal {
    id: i64,
    title: String,
    seconds: i64,
    rounds: i64,
}

#[derive(Serialize)]
pub struct CollectionStats {
    groups: Vec<CollectionTotal>,
    /// Individual focus sessions directly inside the selected collection.
    items: Vec<FocusItemTotal>,
    total_seconds: i64,
}

pub fn collection_stats(
    conn: &Connection,
    from: i64,
    to: i64,
    parent_id: Option<i64>,
) -> Result<CollectionStats> {
    let mut statement = sql(conn.prepare(
        "WITH RECURSIVE buckets(id, bucket_id) AS (
            SELECT id, id FROM collections WHERE parent_id IS ?3
            UNION ALL
            SELECT c.id, b.bucket_id FROM collections c JOIN buckets b ON c.parent_id = b.id
        )
        SELECT b.bucket_id, c.name, SUM(s.duration_secs), COUNT(*)
        FROM sessions s
        LEFT JOIN focus_items f ON f.id = s.focus_item_id
        LEFT JOIN buckets b ON b.id = f.collection_id
        LEFT JOIN collections c ON c.id = b.bucket_id
        WHERE s.round_type = 'work' AND s.completed = 1
            AND s.started_at >= ?1 AND s.started_at < ?2
            AND (b.id IS NOT NULL OR f.collection_id IS ?3)
        GROUP BY b.bucket_id ORDER BY SUM(s.duration_secs) DESC, b.bucket_id",
    ))?;
    let rows = sql(statement.query_map(params![from, to, parent_id], |row| {
        Ok(CollectionTotal {
            id: row.get(0)?,
            name: row.get(1)?,
            seconds: row.get(2)?,
            rounds: row.get(3)?,
        })
    }))?;
    let groups: Vec<CollectionTotal> = sql(rows.collect())?;
    let total_seconds = groups.iter().map(|group| group.seconds).sum();

    // Drill-down detail: completed time per individual focus session that
    // lives directly in this collection (empty for the root / all view).
    let mut item_stmt = sql(conn.prepare(
        "SELECT f.id, f.title, SUM(s.duration_secs), COUNT(*)
         FROM sessions s
         JOIN focus_items f ON f.id = s.focus_item_id
         WHERE s.round_type = 'work' AND s.completed = 1
             AND s.started_at >= ?1 AND s.started_at < ?2
             AND f.collection_id IS ?3
         GROUP BY f.id, f.title
         ORDER BY SUM(s.duration_secs) DESC, f.id",
    ))?;
    let items: Vec<FocusItemTotal> =
        sql(item_stmt.query_map(params![from, to, parent_id], |row| {
            Ok(FocusItemTotal {
                id: row.get(0)?,
                title: row.get(1)?,
                seconds: row.get(2)?,
                rounds: row.get(3)?,
            })
        }))?
        .flatten()
        .collect();

    Ok(CollectionStats {
        groups,
        items,
        total_seconds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{migrations, queries};

    fn database() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        migrations::run(&conn).unwrap();
        conn
    }

    #[test]
    fn renaming_preserves_parent_and_completed_round_ownership() {
        let conn = database();
        let parent = save_collection(&conn, None, None, "数学").unwrap();
        let child = save_collection(&conn, None, Some(parent), "离散").unwrap();
        let item = save_item(&conn, None, Some(child), "会话 1").unwrap();
        let round = queries::insert_focus_round(&conn, "work", 600, Some(item)).unwrap();
        queries::complete_session(&conn, round, true).unwrap();

        rename_collection(&conn, child, "  离散数学  ").unwrap();
        rename_item(&conn, item, "  图论课  ").unwrap();
        let renamed = collections(&conn)
            .unwrap()
            .into_iter()
            .find(|entry| entry.id == child)
            .unwrap();
        let entries = focus_items(&conn, Some(child), 0).unwrap();
        assert_eq!(
            (renamed.name.as_str(), renamed.parent_id),
            ("离散数学", Some(parent))
        );
        assert_eq!(
            (
                entries[0].id,
                entries[0].title.as_str(),
                entries[0].completed_secs
            ),
            (item, "图论课", 600)
        );
        assert!(rename_item(&conn, item, "  ").is_err());
        let sibling = save_collection(&conn, None, Some(parent), "组合").unwrap();
        assert!(rename_collection(&conn, sibling, "离散数学").is_err());
    }

    #[test]
    fn validates_collection_moves_and_protects_active_items_from_archive() {
        let conn = database();
        let math = save_collection(&conn, None, None, "数学学习").unwrap();
        let discrete = save_collection(&conn, None, Some(math), "离散数学").unwrap();
        let graphs = save_collection(&conn, None, Some(discrete), "图论").unwrap();
        let reading = save_collection(&conn, None, None, "阅读").unwrap();
        assert!(save_collection(&conn, None, None, " 数学学习 ").is_err());
        assert!(save_collection(&conn, None, Some(graphs), "第四层").is_err());
        assert!(save_collection(&conn, Some(math), Some(graphs), "数学学习").is_err());
        assert!(save_collection(&conn, Some(math), Some(reading), "数学学习").is_err());
        assert_eq!(
            save_collection(&conn, Some(discrete), Some(reading), "离散数学").unwrap(),
            discrete
        );
        let item = save_item(&conn, None, Some(graphs), "会话 1").unwrap();
        assert_eq!(collection_archive_count(&conn, reading).unwrap(), (3, 1));
        assert!(archive_collection(&conn, reading, true, Some(item)).is_err());
        archive_collection(&conn, reading, true, None).unwrap();
        assert!(active_item(&conn, item).is_err());
        archive_collection(&conn, reading, false, None).unwrap();
        active_item(&conn, item).unwrap();
    }

    #[test]
    fn groups_only_completed_work_and_reclassifies_moved_history() {
        let conn = database();
        let math = save_collection(&conn, None, None, "数学").unwrap();
        let discrete = save_collection(&conn, None, Some(math), "离散").unwrap();
        let reading = save_collection(&conn, None, None, "阅读").unwrap();
        let direct = save_item(&conn, None, Some(math), "矩阵乘法").unwrap();
        let moved = save_item(&conn, None, Some(discrete), "会话 1").unwrap();
        let book = save_item(&conn, None, Some(reading), "阅读笔记").unwrap();
        for (kind, seconds, item, completed) in [
            ("work", 600, Some(direct), true),
            ("work", 1200, Some(moved), true),
            ("work", 900, Some(book), true),
            ("work", 300, None, true),
            ("work", 1500, Some(moved), false),
            ("short-break", 300, Some(moved), true),
        ] {
            let id = queries::insert_focus_round(&conn, kind, seconds, item).unwrap();
            queries::complete_session(&conn, id, completed).unwrap();
        }
        conn.execute_batch("UPDATE sessions SET started_at = 100;")
            .unwrap();
        let group_seconds = |parent| {
            let result = collection_stats(&conn, 100, 101, parent).unwrap();
            (
                result.total_seconds,
                result
                    .groups
                    .iter()
                    .map(|g| (g.id, g.seconds))
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            group_seconds(None),
            (
                3000,
                vec![(Some(math), 1800), (Some(reading), 900), (None, 300)]
            )
        );
        assert_eq!(
            group_seconds(Some(math)),
            (1800, vec![(Some(discrete), 1200), (None, 600)])
        );
        let math_stats = collection_stats(&conn, 100, 101, Some(math)).unwrap();
        assert_eq!(
            math_stats
                .items
                .iter()
                .map(|entry| (entry.title.as_str(), entry.seconds, entry.rounds))
                .collect::<Vec<_>>(),
            vec![("矩阵乘法", 600, 1)]
        );
        assert_eq!(
            collection_stats(&conn, 99, 100, None)
                .unwrap()
                .total_seconds,
            0
        );
        let heatmap = serde_json::to_value(queries::get_heatmap_data(&conn).unwrap()).unwrap();
        save_item(&conn, Some(moved), Some(reading), "会话 1").unwrap();
        archive_collection(&conn, reading, true, None).unwrap();
        assert_eq!(
            group_seconds(None),
            (
                3000,
                vec![(Some(reading), 2100), (Some(math), 600), (None, 300)]
            )
        );
        assert_eq!(
            serde_json::to_value(queries::get_heatmap_data(&conn).unwrap()).unwrap(),
            heatmap
        );
        assert_eq!(item_rounds(&conn, moved, 0).unwrap().len(), 2);
    }

    #[test]
    fn deleting_an_item_removes_its_sessions_and_their_statistics() {
        let conn = database();
        let collection = save_collection(&conn, None, None, "数学").unwrap();
        let kept = save_item(&conn, None, Some(collection), "保留").unwrap();
        let removed = save_item(&conn, None, Some(collection), "待删除").unwrap();
        for (item, completed) in [(removed, true), (removed, false), (kept, true)] {
            let round = queries::insert_focus_round(&conn, "work", 600, Some(item)).unwrap();
            queries::complete_session(&conn, round, completed).unwrap();
        }
        conn.execute_batch("UPDATE sessions SET started_at = 100;")
            .unwrap();

        // Statistics are computed from the `sessions` rows, so they must shrink
        // to the remaining item after deleting the session and its history.
        let before = collection_stats(&conn, 100, 101, Some(collection)).unwrap();
        assert_eq!((before.total_seconds, before.items.len()), (1200, 2));

        delete_item(&conn, removed).unwrap();

        let item_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM focus_items WHERE id = ?",
                [removed],
                |row| row.get(0),
            )
            .unwrap();
        let session_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sessions WHERE focus_item_id = ?",
                [removed],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!((item_count, session_count), (0, 0));
        // Unrelated sessions are untouched.
        assert!(focus_items(&conn, Some(collection), 0)
            .unwrap()
            .iter()
            .any(|entry| entry.id == kept));
        assert_eq!(item_rounds(&conn, kept, 0).unwrap().len(), 1);
        let after = collection_stats(&conn, 100, 101, Some(collection)).unwrap();
        assert_eq!((after.total_seconds, after.items.len()), (600, 1));
        assert_eq!(after.items[0].id, kept);

        // Deleting a row that no longer exists is reported, not silently ignored.
        assert_eq!(
            delete_item(&conn, removed).unwrap_err(),
            "session not found".to_string()
        );
    }

    #[test]
    fn deleting_a_collection_removes_its_subtree_and_history() {
        let conn = database();
        let root = save_collection(&conn, None, None, "根专栏").unwrap();
        let child = save_collection(&conn, None, Some(root), "子专栏").unwrap();
        let grandchild = save_collection(&conn, None, Some(child), "孙专栏").unwrap();
        let sibling = save_collection(&conn, None, None, "保留专栏").unwrap();

        let root_item = save_item(&conn, None, Some(root), "根会话").unwrap();
        let child_item = save_item(&conn, None, Some(child), "子会话").unwrap();
        let kept_item = save_item(&conn, None, Some(sibling), "保留会话").unwrap();
        for item in [root_item, child_item, kept_item] {
            let round = queries::insert_focus_round(&conn, "work", 600, Some(item)).unwrap();
            queries::complete_session(&conn, round, true).unwrap();
        }

        assert!(collection_contains_item(&conn, root, child_item).unwrap());
        assert!(!collection_contains_item(&conn, sibling, child_item).unwrap());

        delete_collection(&conn, root).unwrap();

        let collection_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM collections WHERE id IN (?, ?, ?)",
                [root, child, grandchild],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(collection_count, 0, "the whole subtree must be removed");
        let item_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM focus_items WHERE collection_id IN (?, ?, ?)",
                [root, child, grandchild],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(item_count, 0);
        let session_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sessions WHERE focus_item_id IN (?, ?)",
                [root_item, child_item],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(session_count, 0);

        // Sibling collection and its item/session are untouched.
        assert!(collection_contains_item(&conn, sibling, kept_item).unwrap());
        assert_eq!(item_rounds(&conn, kept_item, 0).unwrap().len(), 1);
        assert_eq!(
            delete_collection(&conn, root).unwrap_err(),
            "collection not found".to_string()
        );
    }
}
