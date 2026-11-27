// Trials beside a node.md (`trials.jsonl`). Contract: ~/syncthing/templates/trials.md.
// Reading and the guarded append both live in Rust (src-tauri/src/trials.rs); this is the typed
// door to them. Values pass through verbatim: an unknown verdict or extra key is shown, not fixed.

export type Verdict = 'supports' | 'undercuts' | 'neutral' | 'broke-usefully';

export type Trial = {
  id: string;
  date: string;
  /** Node id (never a path). */
  node: string;
  /** Written before the run. May be absent only when `predicted_after` is true. */
  predicted?: string;
  /** The prediction came after the run. A steered workflow, not a weaker trial. */
  predicted_after?: boolean;
  changed?: string;
  outcome: string;
  verdict: Verdict | string;
  curveball?: string;
  evidence?: string;
  artifact?: string;
  /** Id of an earlier trial this line corrects (lines are never edited). */
  supersedes?: string;
  /** Set by the writer; the write guard compares it. */
  dateModified?: string;
  [key: string]: unknown;
};

export type TrialSet = {
  trials: Trial[];
  bad_lines: string[];
  conflict_copies: string[];
};

const EMPTY: TrialSet = { trials: [], bad_lines: [], conflict_copies: [] };

function hasTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Trials for the node folder `dir` (the folder holding node.md). Empty outside Tauri. */
export async function loadTrials(dir: string): Promise<TrialSet> {
  if (!hasTauri()) return EMPTY;
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<TrialSet>('read_trials', { dir });
}

/** Append one trial under the write guard. Rejects duplicate ids and unknown verdicts. */
export async function appendTrial(dir: string, trial: Omit<Trial, 'dateModified'>): Promise<Trial> {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<Trial>('append_trial', { dir, trial });
}
