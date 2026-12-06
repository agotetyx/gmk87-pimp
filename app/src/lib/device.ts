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

/** Key Lighting effect names, from the vendor VIA definition (protocol.md §4.1). */
export const EFFECTS = [
  "Off", "Wave", "Colour Cloud", "Vortex", "Mix Colour", "Breathe", "Light", "Slowly Off",
  "Stone", "Laser", "Starry", "Flowers Open", "Traverse", "Wave Bar", "Meteor", "Rain",
  "Scan", "Trigger Colour", "Centre Spread",
];

export const SCREEN_SOURCES: Record<string, string> = {
  clock: "Built-in Clock",
  slot1: "Slot 1",
  slot2: "Slot 2",
};
