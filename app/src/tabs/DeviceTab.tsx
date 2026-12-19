import { DeviceStatus, EFFECTS, SCREEN_SOURCES, refresh, syncClock } from "../lib/device";

export function DeviceTab({ status }: { status: DeviceStatus }) {
  if (status.state === "bluetooth") {
    return (
      <Empty
        title={`Connected via Bluetooth ${status.slot}`}
        body="Settings can't be changed over Bluetooth: the keyboard doesn't offer a settings channel there. Use the 2.4 GHz receiver or a cable."
      />
    );
  }
  if (status.state === "disconnected") {
    return <Empty title="No GMK87 found" body="Connect the keyboard with its USB cable, or plug in its 2.4 GHz receiver." />;
  }
  if (status.link === "receiver") {
    return (
      <div className="stack">
        <section className="card">
          <h2>Keyboard</h2>
          <dl>
            <dt>Model</dt><dd>Zuoya GMK87</dd>
            <dt>Connection</dt><dd>2.4 GHz receiver</dd>
            <dt>VIA protocol</dt><dd>{status.viaProtocol ?? "no answer yet"}</dd>
            <dt>Over 2.4 GHz</dt>
            <dd>Keymap, and Key Lighting effect, brightness, speed and colour.</dd>
            <dt>Needs the cable</dt>
            <dd>Screen uploads, clock sync, rainbow, direction, the Logo Bar, Win-lock, and reading the current settings.</dd>
          </dl>
          {status.error && <p className="error">{status.error}</p>}
          <button onClick={refresh}>Refresh</button>
        </section>
      </div>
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
