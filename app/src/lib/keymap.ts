import { invoke } from "@tauri-apps/api/core";

export interface Pos {
  layer: number;
  row: number;
  col: number;
}

export interface LayoutKey {
  row: number;
  col: number;
  x: number;
  y: number;
  w: number;
}

export interface Choice {
  code: number;
  label: string;
  group: string;
}

export interface KeymapView {
  viaProtocol: number;
  /** [layer][row][col] */
  layers: number[][][];
  original: number[][][];
  labels: Record<string, string>;
  layout: LayoutKey[];
  picker: Choice[];
  /** Factory Layer 0 Keycode of each layout key, same order. */
  factoryBase: number[];
  fnCodes: number[];
  locked: Pos[];
  originalJustSaved: boolean;
}

export interface BackupView {
  layers: number[][][];
  labels: Record<string, string>;
}

export interface Change {
  pos: Pos;
  code: number;
}

export const LAYER_NAMES = ["Normal", "Hold Fn", "Layer 2", "Layer 3"];

export const posKey = (p: Pos) => `${p.layer},${p.row},${p.col}`;
export const parsePosKey = (k: string): Pos => {
  const [layer, row, col] = k.split(",").map(Number);
  return { layer, row, col };
};

export const readKeymap = () => invoke<KeymapView>("read_keymap");
export const writeKeys = (changes: Change[], allowNoFn: boolean) =>
  invoke<KeymapView>("write_keys", { changes, allowNoFn });
export const saveBackup = (path: string) => invoke("save_keymap_backup", { path });
export const loadBackup = (path: string, viaProtocol: number) =>
  invoke<BackupView>("load_keymap_backup", { path, viaProtocol });

/** Changes that would turn `from` into `to`, skipping positions without a physical key and locked ones. */
export function diffLayers(view: KeymapView, from: number[][][], to: number[][][]): Change[] {
  const locked = new Set(view.locked.map(posKey));
  const out: Change[] = [];
  for (let layer = 0; layer < from.length; layer++) {
    for (const k of view.layout) {
      const pos = { layer, row: k.row, col: k.col };
      if (locked.has(posKey(pos))) continue;
      if (from[layer][k.row][k.col] !== to[layer][k.row][k.col]) out.push({ pos, code: to[layer][k.row][k.col] });
    }
  }
  return out;
}

/** Number of Fn Keys on Layer 0 once `pending` is applied. */
export function fnCountAfter(view: KeymapView, pending: Map<string, number>): number {
  return view.layout.filter((k) => {
    const key = posKey({ layer: 0, row: k.row, col: k.col });
    const code = pending.get(key) ?? view.layers[0][k.row][k.col];
    return view.fnCodes.includes(code);
  }).length;
}

/** Knob tags drawn on the virtual knob positions. */
export function knobTag(row: number, col: number): string | null {
  if (row === 7 && col === 0) return "Knob ↺";
  if (row === 7 && col === 1) return "Knob ↻";
  if (row === 0 && col === 14) return "Knob press";
  return null;
}
