import { useEffect, useRef, useState } from "react";
import {
  DeviceStatus, EFFECTS, LOGO_COLORS, LOGO_MODES, SettingsPatch, SettingsView, applySettings,
} from "../lib/device";

/** Raw speed is 0 = fastest … 9 = slowest; the slider shows slow → fast. */
const MAX_SPEED = 9;
/** Byte 30's value on the owner's Keyboard before testing began. */
const BYTE_30_ORIGINAL = 2;

const toHex = (rgb: [number, number, number]) => "#" + rgb.map((v) => v.toString(16).padStart(2, "0")).join("");
const fromHex = (hex: string): [number, number, number] => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) as [number, number, number];

/**
 * Edits are shown at once and sent to the Keyboard after a short pause, so dragging a slider
 * makes one write rather than dozens (every write erases a flash page).
 */
function usePendingChanges(settings: SettingsView | null, busy: boolean) {
  const [pending, setPending] = useState<SettingsPatch>({});
  const queued = useRef<SettingsPatch>({});
  const timer = useRef<number | undefined>(undefined);
  const sent = useRef(false);

  // Once the Keyboard has answered our write, its state is the truth again.
  useEffect(() => {
    if (sent.current && !busy) {
      sent.current = false;
      setPending({});
    }
  }, [settings, busy]);

  const change = (patch: SettingsPatch) => {
    setPending((p) => ({ ...p, ...patch }));
    queued.current = { ...queued.current, ...patch };
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => {
      const toSend = queued.current;
      queued.current = {};
      sent.current = true;
      applySettings(toSend);
    }, 450);
  };

  useEffect(() => () => window.clearTimeout(timer.current), []);
  const view = settings ? { ...settings, ...pending } : null;
  return { view, change, dirty: Object.keys(pending).length > 0 };
}

export function LightingTab({ status }: { status: DeviceStatus }) {
  const connected = status.state === "connected" ? status : null;
  const { view, change, dirty } = usePendingChanges(connected?.settings ?? null, connected?.busy ?? false);

  if (!connected || !view) {
    return <p className="muted">Connect the keyboard with its cable to change lighting.</p>;
  }
  const locked = !connected.writable || connected.unstable;
  const effect = EFFECTS[view.effect];
  const usesColor = effect?.color === "custom";
  const logoMode = LOGO_MODES.find((m) => m.value === view.logoMode);

  return (
    <div className="stack">
      <StatusLine saving={dirty || connected.busy} error={connected.error} unstable={connected.unstable} />

      <section className="card">
        <h2>Key Lighting</h2>
        <EffectGroup title="Reactive" hint="Respond to your typing" reactive locked={locked} current={view.effect} onPick={(i) => change({ effect: i })} />
        <EffectGroup title="Ambient" hint="Animate on their own" reactive={false} locked={locked} current={view.effect} onPick={(i) => change({ effect: i })} />
        <label className="row off-toggle">
          <input type="checkbox" checked={view.effect === 0} disabled={locked} onChange={(e) => change({ effect: e.target.checked ? 0 : 6 })} />
          Key Lighting off
        </label>

        <div className="controls">
          <Slider label="Brightness" min={0} max={9} value={view.brightness} disabled={locked} onChange={(v) => change({ brightness: v })} />
          <Slider
            label="Speed" min={0} max={MAX_SPEED} value={MAX_SPEED - Math.min(view.speed, MAX_SPEED)} disabled={locked}
            ends={["Slow", "Fast"]} onChange={(v) => change({ speed: MAX_SPEED - v })}
          />
          <label className="row">
            <input type="checkbox" checked={view.reverseDirection} disabled={locked} onChange={(e) => change({ reverseDirection: e.target.checked })} />
            Reverse direction
          </label>
        </div>

        <div className="controls">
          <h3>Colour</h3>
          {effect?.color === "rainbow" && <p className="muted">{effect.name} always uses rainbow colours.</p>}
          {effect?.color === "palette" && <p className="muted">{effect.name} uses its own built-in colours.</p>}
          {usesColor && (
            <>
              <label className="row">
                <input type="checkbox" checked={view.rainbow} disabled={locked} onChange={(e) => change({ rainbow: e.target.checked })} />
                Rainbow
              </label>
              {!view.rainbow && (
                <label className="row">
                  <input type="color" value={toHex(view.color)} disabled={locked} onChange={(e) => change({ color: fromHex(e.target.value) })} />
                  {toHex(view.color)}
                </label>
              )}
            </>
          )}
        </div>
      </section>

      <section className="card">
        <h2>Logo Bar</h2>
        <div className="controls">
          <label className="row">
            Mode
            <select value={view.logoMode} disabled={locked} onChange={(e) => change({ logoMode: Number(e.target.value) })}>
              {LOGO_MODES.map((m) => <option key={m.value} value={m.value}>{m.name}</option>)}
              {!logoMode && <option value={view.logoMode} disabled>Mode {view.logoMode} (not supported)</option>}
            </select>
          </label>
          <Slider
            label="Brightness" min={0} max={9} value={view.logoBrightness} disabled={locked || logoMode?.brightness === false}
            ends={["Off", "Max"]} onChange={(v) => change({ logoBrightness: v })}
          />
          {logoMode?.brightness === false && <p className="muted small">Brightness doesn't apply in {logoMode.name} mode.</p>}
          <label className="row">
            <input type="checkbox" checked={view.logoRainbow} disabled={locked} onChange={(e) => change({ logoRainbow: e.target.checked })} />
            Rainbow
          </label>
          {!view.logoRainbow && (
            <div className="swatches">
              {LOGO_COLORS.map((c, i) => (
                <button
                  key={c.name} title={c.name} disabled={locked}
                  className={i === view.logoColor ? "logo-swatch active" : "logo-swatch"}
                  style={{ background: c.css }} onClick={() => change({ logoColor: i })}
                >
                  {c.name === "Off" ? "Off" : ""}
                </button>
              ))}
            </div>
          )}
        </div>
        <details className="experimental">
          <summary>Experimental: byte 30</summary>
          <p className="muted small">
            Nobody knows what this setting does yet. It sits next to the Logo Bar brightness. Try values and watch the
            Logo Bar (and the rest of the keyboard). It was {BYTE_30_ORIGINAL} before testing.
          </p>
          <Slider label="Byte 30" min={0} max={9} value={view.logoByte30} disabled={locked} onChange={(v) => change({ logoByte30: v })} />
          <button disabled={locked || view.logoByte30 === BYTE_30_ORIGINAL} onClick={() => change({ logoByte30: BYTE_30_ORIGINAL })}>
            Reset to {BYTE_30_ORIGINAL}
          </button>
        </details>
        <p className="muted small">Some mode names come from another project and haven't all been checked on this keyboard yet.</p>
      </section>

      <section className="card">
        <h2>Keys</h2>
        <label className="row">
          <input type="checkbox" checked={view.winLock} disabled={locked} onChange={(e) => change({ winLock: e.target.checked })} />
          Win-lock (disables the Windows key)
        </label>
      </section>
    </div>
  );
}

function StatusLine({ saving, error, unstable }: { saving: boolean; error: string | null; unstable: boolean }) {
  if (unstable) return <p className="error">The keyboard keeps reconnecting, so changes are paused. Plug the cable straight into the computer.</p>;
  if (error) return <p className="error">{error}</p>;
  return <p className="muted small">{saving ? "Saving to keyboard…" : "Changes are saved to the keyboard automatically."}</p>;
}

function Slider(props: {
  label: string; min: number; max: number; value: number; disabled: boolean;
  ends?: [string, string]; onChange: (v: number) => void;
}) {
  return (
    <label className="slider">
      <span>{props.label}</span>
      {props.ends && <span className="muted small">{props.ends[0]}</span>}
      <input type="range" min={props.min} max={props.max} step={1} value={props.value} disabled={props.disabled}
        onChange={(e) => props.onChange(Number(e.target.value))} />
      {props.ends ? <span className="muted small">{props.ends[1]}</span> : <span className="value">{props.value}</span>}
    </label>
  );
}

function EffectGroup(props: {
  title: string; hint: string; reactive: boolean; locked: boolean; current: number; onPick: (i: number) => void;
}) {
  const items = EFFECTS.map((e, i) => ({ ...e, i })).filter((e) => e.i !== 0 && Boolean(e.reactive) === props.reactive);
  return (
    <div className="effect-group">
      <h3>
        {props.title} <span className="muted small">· {props.hint}</span>
      </h3>
      <div className="effects">
        {items.map((e) => (
          <button key={e.name} disabled={props.locked} className={e.i === props.current ? "effect active" : "effect"} onClick={() => props.onPick(e.i)}>
            {e.name}
          </button>
        ))}
      </div>
    </div>
  );
}
