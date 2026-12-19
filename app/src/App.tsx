import { ask } from "@tauri-apps/plugin-dialog";
import { useCallback, useState } from "react";
import { useDeviceStatus } from "./lib/device";
import { DeviceTab } from "./tabs/DeviceTab";
import { KeymapTab } from "./tabs/KeymapTab";
import { LightingTab } from "./tabs/LightingTab";
import { ScreenTab } from "./tabs/ScreenTab";
import "./App.css";

const TABS = ["Lighting", "Screen", "Keymap", "Device"] as const;
type Tab = (typeof TABS)[number];

export default function App() {
  const status = useDeviceStatus();
  const [tab, setTab] = useState<Tab>("Lighting");
  const [keymapDirty, setKeymapDirty] = useState(false);
  const onDirtyChange = useCallback((d: boolean) => setKeymapDirty(d), []);

  const switchTo = async (t: Tab) => {
    if (tab === "Keymap" && t !== "Keymap" && keymapDirty) {
      const leave = await ask("Your key changes haven't been applied. Leave and lose them?", {
        title: "Unapplied changes",
        kind: "warning",
        okLabel: "Leave",
        cancelLabel: "Stay",
      });
      if (!leave) return;
      setKeymapDirty(false);
    }
    setTab(t);
  };

  const badge =
    status.state === "bluetooth"
      ? `GMK87 · Bluetooth ${status.slot}`
      : status.state !== "connected"
      ? "Not connected"
      : status.link === "receiver"
        ? "GMK87 · 2.4 GHz"
        : `GMK87 ${status.firmware}${status.writable ? "" : " · read-only"}`;

  return (
    <div className="app">
      <header>
        <h1>Keyboard Pimp</h1>
        <span className={`badge ${status.state}`}>{badge}</span>
      </header>
      <nav>
        {TABS.map((t) => (
          <button key={t} className={t === tab ? "active" : ""} onClick={() => switchTo(t)}>
            {t}
          </button>
        ))}
      </nav>
      <main>
        {tab === "Lighting" && <LightingTab status={status} />}
        {tab === "Device" && <DeviceTab status={status} />}
        {tab === "Screen" && <ScreenTab status={status} />}
        {tab === "Keymap" && <KeymapTab status={status} onDirtyChange={onDirtyChange} />}
      </main>
    </div>
  );
}
