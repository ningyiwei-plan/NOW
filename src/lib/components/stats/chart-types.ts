/** One categorical slice shared by the donut chart, legend rows and data table. */
export interface StatsSlice {
  id: number | null;
  name: string | null;
  label: string;
  seconds: number;
  rounds: number;
  /** Percentage of the period total, 0–100. */
  share: number;
  /** CSS colour resolved from the active theme. */
  color: string;
}
