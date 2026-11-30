use rusqlite::{params, Connection, Result};
use serde::Serialize;

// ---------------------------------------------------------------------------
// Session CRUD (DATA-03)
// ---------------------------------------------------------------------------

/// Inserts a new session row when a round begins.
/// Returns the row ID so it can be passed to `complete_session` later.
#[cfg(test)]
pub fn insert_session(conn: &Connection, round_type: &str, duration_secs: u32) -> Result<i64> {
    insert_focus_round(conn, round_type, duration_secs, None)
}

pub fn insert_focus_round(
    conn: &Connection,
    round_type: &str,
    duration_secs: u32,
    item_id: Option<i64>,
) -> Result<i64> {
    let started_at = unix_now();
    conn.execute(
        "INSERT INTO sessions (started_at, round_type, duration_secs, focus_item_id)
         VALUES (?1, ?2, ?3, ?4)",
        params![started_at, round_type, duration_secs, item_id],
    )?;
    let id = conn.last_insert_rowid();
    log::debug!("[db] session started: id={id} type={round_type} duration={duration_secs}s");
    Ok(id)
}

/// Updates a session when the round ends (by completion or skip).
pub fn complete_session(conn: &Connection, session_id: i64, completed: bool) -> Result<()> {
    complete_session_elapsed(conn, session_id, completed, None)
}

/// Updates a session when the round ends.
///
/// `elapsed_secs` is the actual time the user focused. When provided, it
/// replaces the planned `duration_secs` so manually finished or count-up
/// rounds contribute their real duration to statistics.
pub fn complete_session_elapsed(
    conn: &Connection,
    session_id: i64,
    completed: bool,
    elapsed_secs: Option<u32>,
) -> Result<()> {
    let updated = conn.execute(
        "UPDATE sessions
         SET ended_at = ?1, completed = ?2,
             duration_secs = CASE WHEN ?3 IS NOT NULL THEN ?3 ELSE duration_secs END
         WHERE id = ?4",
        params![
            unix_now(),
            completed as i64,
            elapsed_secs.map(|seconds| seconds.max(1)),
            session_id
        ],
    )?;
    if updated == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    log::debug!(
        "[db] session ended: id={session_id} completed={completed} elapsed={elapsed_secs:?}"
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Stats queries
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct SessionStats {
    pub total_work_sessions: i64,
    pub completed_work_sessions: i64,
    /// Sum of duration_secs for all *completed* work sessions.
    pub total_work_secs: i64,
}

pub fn get_all_time_stats(conn: &Connection) -> Result<SessionStats> {
    let total_work_sessions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sessions WHERE round_type = 'work'",
        [],
        |r| r.get(0),
    )?;

    let completed_work_sessions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sessions WHERE round_type = 'work' AND completed = 1",
        [],
        |r| r.get(0),
    )?;

    let total_work_secs: i64 = conn.query_row(
        "SELECT COALESCE(SUM(duration_secs), 0)
         FROM sessions WHERE round_type = 'work' AND completed = 1",
        [],
        |r| r.get(0),
    )?;

    Ok(SessionStats {
        total_work_sessions,
        completed_work_sessions,
        total_work_secs,
    })
}

// ---------------------------------------------------------------------------
// Detailed stats queries (DATA-04)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct DailyStats {
    pub rounds: u32,
    pub focus_mins: u32,
    /// None when no work sessions were started today (avoids 0/0).
    pub completion_rate: Option<f32>,
    /// Completed work rounds per hour of the day (index 0 = midnight).
    pub by_hour: Vec<u32>,
    /// Completed focus minutes per hour of the day (index 0 = midnight), rounded
    /// to the nearest minute per hour bucket. Always 24 entries like `by_hour`.
    pub by_hour_mins: Vec<u32>,
}

#[derive(Debug, Serialize)]
pub struct DayStat {
    /// Local calendar date in "YYYY-MM-DD" format.
    pub date: String,
    pub rounds: u32,
    /// Completed focus minutes on this local day, rounded to the nearest minute.
    pub focus_mins: u32,
}

#[derive(Debug, Serialize)]
pub struct HeatmapEntry {
    /// Local calendar date in "YYYY-MM-DD" format.
    pub date: String,
    pub count: u32,
}

#[derive(Debug, Serialize)]
pub struct StreakInfo {
    pub current: u32,
    pub longest: u32,
}

/// One (local day, local hour) bucket of completed work rounds.
#[derive(Debug, Serialize)]
pub struct InsightCell {
    /// Local calendar date in "YYYY-MM-DD" format.
    pub date: String,
    /// Local hour of day, 0–23.
    pub hour: u32,
    pub rounds: u32,
    /// Completed focus seconds in this bucket (used for durations).
    pub focus_secs: i64,
}

/// Aggregated activity for the trend dashboard (last 30 days by default).
#[derive(Debug, Serialize)]
pub struct InsightStats {
    /// Sparse (day, hour) buckets; days without activity are omitted.
    pub cells: Vec<InsightCell>,
    pub current_streak: u32,
    pub longest_streak: u32,
    /// Number of calendar days with at least one completed round in the range.
    pub active_days: u32,
    pub total_rounds: u32,
    pub total_focus_mins: u32,
}

/// Completed work rounds and focus time for today (local calendar date).
pub fn get_daily_stats(conn: &Connection) -> Result<DailyStats> {
    let today: String = conn.query_row("SELECT date('now', 'localtime')", [], |r| r.get(0))?;

    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sessions
         WHERE round_type = 'work'
         AND date(started_at, 'unixepoch', 'localtime') = ?1",
        [&today],
        |r| r.get(0),
    )?;

    let completed: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sessions
         WHERE round_type = 'work' AND completed = 1
         AND date(started_at, 'unixepoch', 'localtime') = ?1",
        [&today],
        |r| r.get(0),
    )?;

    let focus_secs: i64 = conn.query_row(
        "SELECT COALESCE(SUM(duration_secs), 0) FROM sessions
         WHERE round_type = 'work' AND completed = 1
         AND date(started_at, 'unixepoch', 'localtime') = ?1",
        [&today],
        |r| r.get(0),
    )?;

    let mut by_hour = vec![0u32; 24];
    let mut by_hour_mins = vec![0u32; 24];
    let mut stmt = conn.prepare(
        "SELECT CAST(strftime('%H', datetime(started_at, 'unixepoch', 'localtime')) AS INTEGER) as h,
                COUNT(*) as cnt,
                COALESCE(SUM(duration_secs), 0) as secs
         FROM sessions
         WHERE round_type = 'work' AND completed = 1
         AND date(started_at, 'unixepoch', 'localtime') = ?1
         GROUP BY h",
    )?;
    let rows = stmt.query_map([&today], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, u32>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;
    for row in rows.flatten() {
        let (h, cnt, secs) = row;
        if (0..24).contains(&h) {
            let index = h as usize;
            by_hour[index] = cnt;
            // Round each hour bucket to the nearest minute, matching `focus_mins`.
            by_hour_mins[index] = ((secs + 30) / 60) as u32;
        }
    }

    Ok(DailyStats {
        rounds: completed as u32,
        focus_mins: ((focus_secs + 30) / 60) as u32,
        completion_rate: if total > 0 {
            Some(completed as f32 / total as f32)
        } else {
            None
        },
        by_hour,
        by_hour_mins,
    })
}

/// Completed work rounds per local calendar day for the last 7 days.
pub fn get_weekly_stats(conn: &Connection) -> Result<Vec<DayStat>> {
    let mut stmt = conn.prepare(
        "SELECT date(started_at, 'unixepoch', 'localtime') as day,
                COUNT(*) as rounds,
                COALESCE(SUM(duration_secs), 0) as secs
         FROM sessions
         WHERE round_type = 'work' AND completed = 1
         AND date(started_at, 'unixepoch', 'localtime') >= date('now', 'localtime', '-6 days')
         GROUP BY day
         ORDER BY day",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok(DayStat {
                date: r.get(0)?,
                rounds: r.get(1)?,
                focus_mins: ((r.get::<_, i64>(2)? + 30) / 60) as u32,
            })
        })?
        .collect();
    rows
}

/// Completed work rounds per local calendar day, all time (no date limit).
/// The frontend slices this into per-year views for navigation.
pub fn get_heatmap_data(conn: &Connection) -> Result<Vec<HeatmapEntry>> {
    let mut stmt = conn.prepare(
        "SELECT date(started_at, 'unixepoch', 'localtime') as day,
                COUNT(*) as cnt
         FROM sessions
         WHERE round_type = 'work' AND completed = 1
         GROUP BY day
         ORDER BY day",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok(HeatmapEntry {
                date: r.get(0)?,
                count: r.get(1)?,
            })
        })?
        .collect();
    rows
}

/// Sparse (day, hour) activity buckets for the last `TREND_DAYS` days plus
/// aggregate totals and the current/longest streaks.
pub const TREND_DAYS: i64 = 30;

pub fn get_insight_stats(conn: &Connection) -> Result<InsightStats> {
    let mut stmt = conn.prepare(
        "SELECT date(started_at, 'unixepoch', 'localtime') as day,
                CAST(strftime('%H', datetime(started_at, 'unixepoch', 'localtime')) AS INTEGER) as hour,
                COUNT(*) as rounds,
                COALESCE(SUM(duration_secs), 0) as secs
         FROM sessions
         WHERE round_type = 'work' AND completed = 1
         AND date(started_at, 'unixepoch', 'localtime')
             >= date('now', 'localtime', '-29 days')
         GROUP BY day, hour
         ORDER BY day, hour",
    )?;
    let cells: Vec<InsightCell> = stmt
        .query_map([], |row| {
            Ok(InsightCell {
                date: row.get(0)?,
                hour: row.get::<_, i64>(1)?.clamp(0, 23) as u32,
                rounds: row.get(2)?,
                focus_secs: row.get(3)?,
            })
        })?
        .flatten()
        .collect();

    let total_rounds: u32 = cells.iter().map(|cell| cell.rounds).sum();
    let total_secs: i64 = cells.iter().map(|cell| cell.focus_secs).sum();
    let active_days = {
        let mut active: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for cell in &cells {
            active.insert(cell.date.as_str());
        }
        active.len() as u32
    };
    let streak = get_streak(conn)?;

    Ok(InsightStats {
        cells,
        current_streak: streak.current,
        longest_streak: streak.longest,
        active_days,
        total_rounds,
        total_focus_mins: ((total_secs + 30) / 60) as u32,
    })
}

/// Current and longest work-session streaks (consecutive local calendar days).
/// A streak stays active until midnight: if yesterday had sessions but today does not,
/// the streak is still counted as current.
pub fn get_streak(conn: &Connection) -> Result<StreakInfo> {
    let today: String = conn.query_row("SELECT date('now', 'localtime')", [], |r| r.get(0))?;

    let mut stmt = conn.prepare(
        "SELECT date(started_at, 'unixepoch', 'localtime') as day
         FROM sessions
         WHERE round_type = 'work' AND completed = 1
         GROUP BY day
         ORDER BY day",
    )?;
    let days: Vec<String> = stmt.query_map([], |r| r.get(0))?.flatten().collect();

    Ok(compute_streak(&days, &today))
}

// ---------------------------------------------------------------------------
// Streak helpers
// ---------------------------------------------------------------------------

/// Convert a "YYYY-MM-DD" string to a day number for arithmetic comparison.
/// Uses the proleptic Gregorian calendar; absolute value is arbitrary — only
/// differences between dates matter.
fn date_to_day_num(s: &str) -> Option<i32> {
    let mut parts = s.splitn(3, '-');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: i32 = parts.next()?.parse().ok()?;
    let d: i32 = parts.next()?.parse().ok()?;
    let y = if m <= 2 { y - 1 } else { y };
    let m = if m <= 2 { m + 12 } else { m };
    Some(y * 365 + y / 4 - y / 100 + y / 400 + (153 * m - 457) / 5 + d)
}

pub fn compute_streak(days: &[String], today: &str) -> StreakInfo {
    let nums: Vec<i32> = days.iter().filter_map(|s| date_to_day_num(s)).collect();
    if nums.is_empty() {
        return StreakInfo {
            current: 0,
            longest: 0,
        };
    }

    let today_n = match date_to_day_num(today) {
        Some(n) => n,
        None => {
            return StreakInfo {
                current: 0,
                longest: 0,
            }
        }
    };

    // Current streak — alive if most recent session day is today or yesterday.
    let last = *nums.last().unwrap();
    let current = if last == today_n || last == today_n - 1 {
        let mut count = 0u32;
        let mut expected = last;
        for &n in nums.iter().rev() {
            if n == expected {
                count += 1;
                expected -= 1;
            } else {
                break;
            }
        }
        count
    } else {
        0
    };

    // Longest streak.
    let mut longest = 1u32;
    let mut run = 1u32;
    for i in 1..nums.len() {
        if nums[i] == nums[i - 1] + 1 {
            run += 1;
            if run > longest {
                longest = run;
            }
        } else {
            run = 1;
        }
    }

    StreakInfo { current, longest }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrations;

    fn setup() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        migrations::run(&conn).unwrap();
        conn
    }

    #[test]
    fn insert_and_complete_session() {
        let conn = setup();
        let id = insert_session(&conn, "work", 1500).unwrap();
        assert!(id > 0);

        complete_session(&conn, id, true).unwrap();

        let completed: i64 = conn
            .query_row("SELECT completed FROM sessions WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(completed, 1);
    }

    #[test]
    fn stats_empty_db() {
        let conn = setup();
        let stats = get_all_time_stats(&conn).unwrap();
        assert_eq!(stats.total_work_sessions, 0);
        assert_eq!(stats.completed_work_sessions, 0);
        assert_eq!(stats.total_work_secs, 0);
    }

    #[test]
    fn compute_streak_empty() {
        let info = compute_streak(&[], "2024-03-15");
        assert_eq!(info.current, 0);
        assert_eq!(info.longest, 0);
    }

    #[test]
    fn compute_streak_active_today() {
        let days = vec![
            "2024-03-13".to_string(),
            "2024-03-14".to_string(),
            "2024-03-15".to_string(),
        ];
        let info = compute_streak(&days, "2024-03-15");
        assert_eq!(info.current, 3);
        assert_eq!(info.longest, 3);
    }

    #[test]
    fn compute_streak_active_until_midnight() {
        // Yesterday had sessions, today does not — streak still live.
        let days = vec!["2024-03-13".to_string(), "2024-03-14".to_string()];
        let info = compute_streak(&days, "2024-03-15");
        assert_eq!(info.current, 2);
    }

    #[test]
    fn compute_streak_broken() {
        // Last session was 2 days ago — streak is broken.
        let days = vec!["2024-03-12".to_string(), "2024-03-13".to_string()];
        let info = compute_streak(&days, "2024-03-15");
        assert_eq!(info.current, 0);
    }

    #[test]
    fn compute_streak_longest_across_break() {
        let days = vec![
            "2024-03-01".to_string(),
            "2024-03-02".to_string(),
            "2024-03-03".to_string(),
            "2024-03-10".to_string(),
            "2024-03-11".to_string(),
        ];
        let info = compute_streak(&days, "2024-03-11");
        assert_eq!(info.current, 2);
        assert_eq!(info.longest, 3);
    }

    #[test]
    fn get_daily_stats_empty() {
        let conn = setup();
        let stats = get_daily_stats(&conn).unwrap();
        assert_eq!(stats.rounds, 0);
        assert_eq!(stats.focus_mins, 0);
        assert!(stats.completion_rate.is_none());
        assert_eq!(stats.by_hour.len(), 24);
        assert_eq!(stats.by_hour_mins.len(), 24);
        assert!(stats.by_hour_mins.iter().all(|&mins| mins == 0));
    }

    #[test]
    fn get_daily_stats_focus_mins_per_hour() {
        let conn = setup();
        // Two completed work rounds (25 min + 15 min = 40 min total).
        let first = insert_session(&conn, "work", 1500).unwrap();
        complete_session(&conn, first, true).unwrap();
        let second = insert_session(&conn, "work", 900).unwrap();
        complete_session(&conn, second, true).unwrap();
        // Skipped work and break rounds must not contribute.
        let skipped = insert_session(&conn, "work", 1500).unwrap();
        complete_session(&conn, skipped, false).unwrap();
        let _break = insert_session(&conn, "short-break", 300).unwrap();

        let stats = get_daily_stats(&conn).unwrap();
        assert_eq!(stats.rounds, 2);
        assert_eq!(stats.focus_mins, 40);
        assert_eq!(stats.by_hour.len(), 24);
        assert_eq!(stats.by_hour_mins.len(), 24);
        assert_eq!(stats.by_hour.iter().sum::<u32>(), 2);
        // Two sessions may theoretically cross an hour boundary, but each bucket
        // rounds independently, so the 25 + 15 minutes still add up to 40.
        assert_eq!(stats.by_hour_mins.iter().sum::<u32>(), 40);
        // Minute buckets only exist where a round was completed.
        for (hour, &count) in stats.by_hour.iter().enumerate() {
            assert_eq!(stats.by_hour_mins[hour] > 0, count > 0, "hour {hour}");
        }
    }

    #[test]
    fn get_weekly_stats_reports_focus_mins() {
        let conn = setup();
        let completed = insert_session(&conn, "work", 1500).unwrap();
        complete_session(&conn, completed, true).unwrap();
        let skipped = insert_session(&conn, "work", 1500).unwrap();
        complete_session(&conn, skipped, false).unwrap();
        let _break = insert_session(&conn, "long-break", 900).unwrap();

        let week = get_weekly_stats(&conn).unwrap();
        assert_eq!(week.len(), 1, "only today has completed work rounds");
        assert_eq!(week[0].rounds, 1);
        assert_eq!(week[0].focus_mins, 25);
    }

    #[test]
    fn get_weekly_stats_empty() {
        let conn = setup();
        let stats = get_weekly_stats(&conn).unwrap();
        assert!(stats.is_empty());
    }

    #[test]
    fn get_heatmap_data_empty() {
        let conn = setup();
        let entries = get_heatmap_data(&conn).unwrap();
        assert!(entries.is_empty());
    }

    #[test]
    fn insight_stats_empty() {
        let conn = setup();
        let stats = get_insight_stats(&conn).unwrap();
        assert!(stats.cells.is_empty());
        assert_eq!(stats.total_rounds, 0);
        assert_eq!(stats.total_focus_mins, 0);
        assert_eq!(stats.active_days, 0);
    }

    #[test]
    fn insight_stats_aggregates_completed_rounds() {
        let conn = setup();
        let first = insert_session(&conn, "work", 1500).unwrap();
        complete_session(&conn, first, true).unwrap();
        let second = insert_session(&conn, "work", 900).unwrap();
        complete_session(&conn, second, true).unwrap();
        // Skipped rounds must not be counted.
        let skipped = insert_session(&conn, "work", 1500).unwrap();
        complete_session(&conn, skipped, false).unwrap();

        let stats = get_insight_stats(&conn).unwrap();
        assert_eq!(stats.total_rounds, 2);
        assert_eq!(stats.total_focus_mins, 40);
        assert_eq!(stats.active_days, 1);
        let cell_rounds: u32 = stats.cells.iter().map(|cell| cell.rounds).sum();
        assert_eq!(cell_rounds, 2);
        assert!(stats.cells.iter().all(|cell| cell.hour < 24));
    }

    #[test]
    fn complete_session_elapsed_records_actual_duration() {
        let conn = setup();
        // Planned 25 min, but the user finished after 10 min.
        let id = insert_session(&conn, "work", 1500).unwrap();
        complete_session_elapsed(&conn, id, true, Some(600)).unwrap();

        let stats = get_all_time_stats(&conn).unwrap();
        assert_eq!(stats.completed_work_sessions, 1);
        assert_eq!(
            stats.total_work_secs, 600,
            "actual elapsed must replace planned duration"
        );

        let rounds = item_rounds_for_test(&conn);
        assert_eq!(rounds, vec![(600, true)]);
    }

    fn item_rounds_for_test(conn: &Connection) -> Vec<(i64, bool)> {
        let mut stmt = conn
            .prepare("SELECT duration_secs, completed FROM sessions ORDER BY id")
            .unwrap();
        stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .flatten()
            .collect()
    }

    #[test]
    fn focus_mins_rounds_to_nearest_minute() {
        let conn = setup();

        // 339 s = 5:39 → rounds up to 6 min (remainder 39 ≥ 30).
        let id1 = insert_session(&conn, "work", 339).unwrap();
        complete_session(&conn, id1, true).unwrap();
        let stats = get_daily_stats(&conn).unwrap();
        assert_eq!(stats.focus_mins, 6, "339 s should round to 6 min");

        // Reset and test round-down: 324 s = 5:24 → rounds down to 5 min (remainder 24 < 30).
        let conn2 = setup();
        let id2 = insert_session(&conn2, "work", 324).unwrap();
        complete_session(&conn2, id2, true).unwrap();
        let stats2 = get_daily_stats(&conn2).unwrap();
        assert_eq!(stats2.focus_mins, 5, "324 s should round to 5 min");

        // Exact minute boundary: 1500 s = 25:00 → stays 25 min.
        let conn3 = setup();
        let id3 = insert_session(&conn3, "work", 1500).unwrap();
        complete_session(&conn3, id3, true).unwrap();
        let stats3 = get_daily_stats(&conn3).unwrap();
        assert_eq!(stats3.focus_mins, 25, "1500 s should be exactly 25 min");
    }

    #[test]
    fn stats_counts_correctly() {
        let conn = setup();

        let id1 = insert_session(&conn, "work", 1500).unwrap();
        complete_session(&conn, id1, true).unwrap();

        let id2 = insert_session(&conn, "work", 1500).unwrap();
        complete_session(&conn, id2, false).unwrap(); // skipped

        let _id3 = insert_session(&conn, "short-break", 300).unwrap();

        let stats = get_all_time_stats(&conn).unwrap();
        assert_eq!(stats.total_work_sessions, 2);
        assert_eq!(stats.completed_work_sessions, 1);
        assert_eq!(stats.total_work_secs, 1500);
    }
}
