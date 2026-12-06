import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

export interface SettingsView {
  effect: number;
  brightness: number;
  speed: number;
  reverseDirection: boolean;
  rainbow: boolean;
  color: [number, number, number];
  winLock: boolean;
  logoMode: number;
  logoBrightness: number;
  logoRainbow: boolean;
  logoColor: number;
  screenSource: string;
  slotFrames: [number, number];
  frameDelayMs: number;
  storedClock: string | null;
  rawHex: string;
}

export type DeviceStatus =
  | { state: "disconnected" }
  | { state: "receiverOnly" }
  | {
      state: "connected";
      firmware: string;
      viaProtocol: number | null;
      writable: boolean;
      selectorRepaired: boolean;
      settings: SettingsView | null;
      lastClockSync: string | null;
      unstable: boolean;
      busy: boolean;
      error: string | null;
    };

/** Live Keyboard status from the device worker. */
export function useDeviceStatus(): DeviceStatus {
  const [status, setStatus] = useState<DeviceStatus>({ state: "disconnected" });
  useEffect(() => {
    let active = true;
    invoke<DeviceStatus>("get_status").then((s) => active && setStatus(s));
    const unlisten = listen<DeviceStatus>("device-status", (e) => setStatus(e.payload));
    return () => {
      active = false;
      unlisten.then((f) => f());
    };
  }, []);
  return status;
}

export const refresh = () => invoke("refresh");
export const syncClock = () => invoke("sync_clock");

/** Fields the app can change; unset fields keep the Keyboard's value. */
export type SettingsPatch = Partial<
  Pick<
    SettingsView,
    | "effect" | "brightness" | "speed" | "reverseDirection" | "rainbow" | "color" | "winLock"
    | "logoMode" | "logoBrightness" | "logoRainbow" | "logoColor"
  >
>;

export const applySettings = (patch: SettingsPatch) => invoke("apply_settings", { patch });

/** How an effect uses colour (GMK87Control's static analysis, not yet confirmed on the device). */
export type ColorUse = "none" | "custom" | "rainbow" | "palette";

/** Key Lighting effects: vendor VIA definition names (protocol.md §4.1). */
export const EFFECTS: { name: string; color: ColorUse }[] = [
  { name: "Off", color: "none" },
  { name: "Wave", color: "custom" },
  { name: "Colour Cloud", color: "custom" },
  { name: "Vortex", color: "custom" },
  { name: "Mix Colour", color: "rainbow" },
  { name: "Breathe", color: "custom" },
  { name: "Light", color: "custom" },
  { name: "Slowly Off", color: "custom" },
  { name: "Stone", color: "custom" },
  { name: "Laser", color: "custom" },
  { name: "Starry", color: "custom" },
  { name: "Flowers Open", color: "rainbow" },
  { name: "Traverse", color: "rainbow" },
  { name: "Wave Bar", color: "custom" },
  { name: "Meteor", color: "custom" },
  { name: "Rain", color: "custom" },
  { name: "Scan", color: "custom" },
  { name: "Trigger Colour", color: "palette" },
  { name: "Centre Spread", color: "rainbow" },
];

/** Logo Bar modes (names from gmk87-node, unverified). */
export const LOGO_MODES = [
  "Blinking, one colour",
  "Pulse rainbow",
  "Blinking, one colour (alt)",
  "Fixed colour",
  "Fixed colour (alt)",
];

/** Logo Bar colour presets. */
export const LOGO_COLORS: { name: string; css: string }[] = [
  { name: "Red", css: "#ff3b30" },
  { name: "Orange", css: "#ff9500" },
  { name: "Yellow", css: "#ffcc00" },
  { name: "Green", css: "#34c759" },
  { name: "Teal", css: "#30b0c7" },
  { name: "Blue", css: "#007aff" },
  { name: "Purple", css: "#af52de" },
  { name: "White", css: "#ffffff" },
  { name: "Off", css: "transparent" },
];

export const SCREEN_SOURCES: Record<string, string> = {
  clock: "Built-in Clock",
  slot1: "Slot 1",
  slot2: "Slot 2",
};
