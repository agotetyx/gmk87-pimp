import { DeviceStatus, EFFECTS, SCREEN_SOURCES, refresh, syncClock } from "../lib/device";

export function DeviceTab({ status }: { status: DeviceStatus }) {
  if (status.state === "disconnected") {
    return <Empty title="No GMK87 found" body="Connect the keyboard with its USB cable." />;
  }
  if (status.state === "receiverOnly") {
    return (
      <Empty
        title="Only the 2.4 GHz receiver is connected"
        body="Plug in the keyboard's cable to change settings. Wireless control comes in a later version."
      />
    );
  }

  const s = status.settings;
  return (
    <div className="stack">
      <section className="card">
        <h2>Keyboard</h2>
        <dl>
          <dt>Model</dt><dd>Zuoya GMK87</dd>
          <dt>Firmware</dt><dd>{status.firmware}</dd>
          <dt>VIA protocol</dt><dd>{status.viaProtocol ?? "unknown"}</dd>
          <dt>Access</dt>
          <dd>{status.writable ? "Read and write" : "Read-only (firmware not yet supported)"}</dd>
          <dt>Clock</dt>
          <dd>
            {status.lastClockSync ? `Synced at ${status.lastClockSync}` : "Not synced yet"}{" "}
            <button onClick={syncClock} disabled={!status.writable}>Sync clock</button>
          </dd>
        </dl>
        {status.selectorRepaired && (
          <p className="note">
            The keyboard's VIA setting had been damaged by an older tool, and the knob may not have worked in VIA. It
            has been repaired.
          </p>
        )}
        {status.error && <p className="error">{status.error}</p>}
      </section>

      {s && (
        <section className="card">
          <h2>Current settings</h2>
          <dl>
            <dt>Key Lighting</dt>
            <dd>
              {EFFECTS[s.effect]?.name ?? `Effect ${s.effect}`} · brightness {s.brightness}/9 · speed {s.speed} ·{" "}
              {s.rainbow ? "rainbow" : <Swatch rgb={s.color} />}
            </dd>
            <dt>Logo Bar</dt>
            <dd>
              mode {s.logoMode} · brightness {s.logoBrightness}/9 · {s.logoRainbow ? "rainbow" : `preset ${s.logoColor}`}
            </dd>
            <dt>Win-lock</dt><dd>{s.winLock ? "On" : "Off"}</dd>
            <dt>Screen shows</dt><dd>{SCREEN_SOURCES[s.screenSource] ?? s.screenSource}</dd>
            <dt>Slots</dt>
            <dd>
              {s.slotFrames[0]} + {s.slotFrames[1]} frames · {s.frameDelayMs} ms per frame
            </dd>
          </dl>
          <details>
            <summary>Settings Block (raw)</summary>
            <code className="raw">{s.rawHex}</code>
          </details>
          <button onClick={refresh}>Re-read</button>
        </section>
      )}
    </div>
  );
}

function Swatch({ rgb }: { rgb: [number, number, number] }) {
  const hex = "#" + rgb.map((v) => v.toString(16).padStart(2, "0")).join("");
  return (
    <span className="swatch-wrap">
      <span className="swatch" style={{ background: hex }} /> {hex}
    </span>
  );
}

function Empty({ title, body }: { title: string; body: string }) {
  return (
    <div className="empty">
      <h2>{title}</h2>
      <p>{body}</p>
    </div>
  );
}
