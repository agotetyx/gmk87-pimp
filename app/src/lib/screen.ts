import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

export interface Design {
  id: string;
  name: string;
  created: string;
  frameCount: number;
  delayMs: number;
}

export interface SlotRecord {
  /** False until this app's first Upload: the Slots hold something the app can't see. */
  known: boolean;
  slot1: string | null;
  slot2: string | null;
}

export interface ImageInfo {
  width: number;
  height: number;
  frameCount: number;
  keptFrames: number;
  delayMs: number;
  previewUrl: string;
}

export interface Crop {
  x: number;
  y: number;
  w: number;
  h: number;
}

export const SCREEN_W = 240;
export const SCREEN_H = 135;
export const MAX_FRAMES = 86;
export const MIN_DELAY = 60;

export const listDesigns = () => invoke<Design[]>("list_designs");
export const designFrames = (id: string) => invoke<string[]>("design_frames", { id });
export const renameDesign = (id: string, name: string) => invoke<Design>("rename_design", { id, name });
export const deleteDesign = (id: string) => invoke<void>("delete_design", { id });
export const slotRecord = () => invoke<SlotRecord>("slot_record");
export const inspectImage = (path: string) => invoke<ImageInfo>("inspect_image", { path });
export const createDesign = (path: string, crop: Crop, name: string) => invoke<Design>("create_design", { path, crop, name });
export const uploadSlots = (slot1: string | null, slot2: string | null, frameDelayMs: number, screenSource: string) =>
  invoke<void>("upload_slots", { slot1, slot2, frameDelayMs, screenSource });

export async function pickImage(): Promise<string | null> {
  const picked = await open({
    multiple: false,
    directory: false,
    filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "gif", "bmp"] }],
  });
  return typeof picked === "string" ? picked : null;
}

/** The largest 240:135 rectangle centred in a w×h picture. */
export function coverCrop(w: number, h: number): Crop {
  if (w * SCREEN_H > h * SCREEN_W) {
    const cw = Math.floor((h * SCREEN_W) / SCREEN_H);
    return { x: Math.floor((w - cw) / 2), y: 0, w: cw, h };
  }
  const ch = Math.floor((w * SCREEN_H) / SCREEN_W);
  return { x: 0, y: Math.floor((h - ch) / 2), w, h: ch };
}

/** Frames of a Design, loaded once and cached. */
const cache = new Map<string, Promise<string[]>>();
export function framesOf(id: string): Promise<string[]> {
  if (!cache.has(id)) cache.set(id, designFrames(id).catch((e) => { cache.delete(id); throw e; }));
  return cache.get(id)!;
}
