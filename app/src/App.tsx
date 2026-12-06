import { useState } from "react";
import { useDeviceStatus } from "./lib/device";
import { DeviceTab } from "./tabs/DeviceTab";
import { LightingTab } from "./tabs/LightingTab";
import { ScreenTab } from "./tabs/ScreenTab";
import "./App.css";

const TABS = ["Lighting", "Screen & Designs", "Keymap", "Device"] as const;
type Tab = (typeof TABS)[number];

export default function App() {
  const status = useDeviceStatus();
  const [tab, setTab] = useState<Tab>("Lighting");

  const badge =
    status.state === "connected"
      ? `GMK87 ${status.firmware}${status.writable ? "" : " · read-only"}`
      : status.state === "receiverOnly"
        ? "Receiver only"
        : "Not connected";

  return (
    <div className="app">
      <header>
        <h1>Keyboard Pimp</h1>
        <span className={`badge ${status.state}`}>{badge}</span>
      </header>
      <nav>
        {TABS.map((t) => (
          <button key={t} className={t === tab ? "active" : ""} onClick={() => setTab(t)}>
            {t}
          </button>
        ))}
      </nav>
      <main>
        {tab === "Lighting" && <LightingTab status={status} />}
        {tab === "Device" && <DeviceTab status={status} />}
        {tab === "Screen & Designs" && <ScreenTab status={status} />}
        {tab === "Keymap" && <p className="muted">Keymap is coming in a later milestone.</p>}
      </main>
    </div>
  );
}
