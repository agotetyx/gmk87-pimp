import { useCallback, useEffect, useRef, useState } from "react";
import { Animation } from "../components/Animation";
import { ImportDialog } from "../components/ImportDialog";
import { DeviceStatus, applySettings, refresh } from "../lib/device";
import {
  Design, ImageInfo, MAX_FRAMES, MIN_DELAY, SlotRecord, deleteDesign, inspectImage, listDesigns, pickImage,
  renameDesign, slotRecord, uploadSlots,
} from "../lib/screen";

type Slot = "slot1" | "slot2";
type Draft = Record<Slot, string | null>;

/** Measured at Gate D: 2,348 packets in 5.7 s for 2 Frames. */
const SECONDS_PER_FRAME = 2.9;
/** The keyboard erases its memory before the frames go: about 30 s for 84–86 Frames (owner's Keyboard). */
const ERASE_SECONDS_PER_FRAME = 0.35;

function formatDuration(seconds: number): string {
  const s = Math.max(1, Math.round(seconds));
  return s < 90 ? `${s} s` : `${Math.round(s / 60)} min`;
}

const SOURCES: { value: string; label: string }[] = [
  { value: "clock", label: "Built-in Clock" },
  { value: "slot1", label: "Slot 1" },
  { value: "slot2", label: "Slot 2" },
];

export function ScreenTab({ status }: { status: DeviceStatus }) {
  // The Screen needs the vendor channel, which the app opens only over the cable.
  const connected = status.state === "connected" && status.link === "cable" ? status : null;
  const wireless = status.state === "connected" && status.link === "receiver";
  const settings = connected?.settings ?? null;

  const [designs, setDesigns] = useState<Design[]>([]);
  const [record, setRecord] = useState<SlotRecord>({ known: false, slot1: null, slot2: null });
  const [draft, setDraft] = useState<Draft>({ slot1: null, slot2: null });
  const [touched, setTouched] = useState<Record<Slot, boolean>>({ slot1: false, slot2: false });
  const [importing, setImporting] = useState<{ path: string; info: ImageInfo } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [sending, setSending] = useState(false);
  const [delay, setDelay] = useState<number | null>(null);
  const delayTimer = useRef<number | undefined>(undefined);

  const reload = useCallback(async () => {
    const [d, r] = await Promise.all([listDesigns(), slotRecord()]);
    setDesigns(d);
    setRecord(r);
    return r;
  }, []);

  useEffect(() => {
    reload().then((r) => setDraft({ slot1: r.known ? r.slot1 : null, slot2: r.known ? r.slot2 : null }));
  }, [reload]);

  const byId = (id: string | null) => designs.find((d) => d.id === id) ?? null;
  const frames = (id: string | null) => byId(id)?.frameCount ?? 1;
  const total = frames(draft.slot1) + frames(draft.slot2);
  const changed = touched.slot1 || touched.slot2;
  const shownDelay = delay ?? settings?.frameDelayMs ?? 100;
  const locked = !connected?.writable || connected?.unstable || sending;

  const choose = (slot: Slot, id: string | null) => {
    setDraft((d) => ({ ...d, [slot]: id }));
    setTouched((t) => ({ ...t, [slot]: true }));
  };

  const changeDelay = (ms: number) => {
    setDelay(ms);
    window.clearTimeout(delayTimer.current);
    delayTimer.current = window.setTimeout(() => {
      applySettings({ frameDelayMs: ms });
    }, 500);
  };
  useEffect(() => () => window.clearTimeout(delayTimer.current), []);

  const importImage = async () => {
    setError(null);
    const path = await pickImage();
    if (!path) return;
    try {
      setImporting({ path, info: await inspectImage(path) });
    } catch (e) {
      setError(String(e));
    }
  };

  const send = async () => {
    if (!record.known && !confirming) {
      setConfirming(true);
      return;
    }
    setConfirming(false);
    setSending(true);
    setError(null);
    // Show what just changed: the one Slot changed, or keep a Slot that is already showing.
    const source =
      touched.slot1 && !touched.slot2 ? "slot1"
        : touched.slot2 && !touched.slot1 ? "slot2"
          : settings?.screenSource === "slot2" ? "slot2" : "slot1";
    try {
      await uploadSlots(draft.slot1, draft.slot2, shownDelay, source);
      setTouched({ slot1: false, slot2: false });
      await reload();
    } catch (e) {
      setError(String(e));
    } finally {
      setSending(false);
    }
  };

  const progress = connected?.upload;

  return (
    <div className="stack wide">
      {!connected && (
        <div className="info-bar" role="status">
          <span className="info-icon" aria-hidden>ⓘ</span>
          <div>
            {wireless
              ? "Connected via 2.4 GHz receiver."
              : status.state === "bluetooth"
                ? `Connected via Bluetooth ${status.slot}.`
                : "Keyboard not connected."}
            <br />
            Screen uploads and display settings require a wired connection. You can still build your Library.
          </div>
        </div>
      )}

      {connected && (
        <section className="card">
          <h2>Screen shows</h2>
          {settings ? (
            <div className="segmented">
              {SOURCES.map((s) => (
                <button key={s.value} disabled={locked} className={settings.screenSource === s.value ? "active" : ""}
                  onClick={() => applySettings({ screenSource: s.value })}>
                  {s.label}
                </button>
              ))}
            </div>
          ) : (
            <p className="muted">
              The keyboard's settings haven't been read yet. <button onClick={refresh}>Read settings</button>
            </p>
          )}
        </section>
      )}

      <section className="card">
        <h2>Slots</h2>
        <p className="muted small">
          The keyboard holds two designs at a time. Sending replaces both, so the app re-sends the one you didn't change.
        </p>
        <div className="slots">
          {(["slot1", "slot2"] as Slot[]).map((slot, i) => {
            const unknown = !record.known && !touched[slot];
            return (
              <div key={slot} className="slot">
                <h3>Slot {i + 1}{touched[slot] && <span className="badge-small">changed</span>}</h3>
                {unknown ? (
                  <div className="screen empty-screen" style={{ width: 240, height: 135 }}>
                    Unknown: put there by another app
                  </div>
                ) : (
                  <Animation id={draft[slot]} delayMs={shownDelay} />
                )}
                <select value={unknown ? "" : draft[slot] ?? "empty"} disabled={sending}
                  onChange={(e) => choose(slot, e.target.value === "empty" ? null : e.target.value)}>
                  {unknown && <option value="" disabled>Choose a design…</option>}
                  <option value="empty">Empty</option>
                  {designs.map((d) => <option key={d.id} value={d.id}>{d.name} ({d.frameCount} {d.frameCount === 1 ? "frame" : "frames"})</option>)}
                </select>
              </div>
            );
          })}
        </div>

        <label className="slider">
          <span>Frame delay</span>
          <span className="muted small">Fast</span>
          <input type="range" min={MIN_DELAY} max={1000} step={10} value={shownDelay} disabled={locked}
            onChange={(e) => changeDelay(Number(e.target.value))} />
          <span className="value delay">{shownDelay} ms</span>
        </label>
        <p className="muted small">One delay for both Slots: the keyboard has a single setting for it.</p>

        <div className="send-row">
          <button className="primary" disabled={locked || !changed || total > MAX_FRAMES || !connected} onClick={send}>
            {sending ? "Sending…" : "Send to keyboard"}
          </button>
          <span className={total > MAX_FRAMES ? "error-text small" : "muted small"}>
            {total}/{MAX_FRAMES} frames · about {formatDuration(total * (SECONDS_PER_FRAME + ERASE_SECONDS_PER_FRAME))}
          </span>
        </div>
        {confirming && (
          <div className="note">
            <p>
              The keyboard's current images will be replaced. They were put there by another app, so they can't be read
              back or kept.
            </p>
            <div className="modal-actions">
              <button onClick={() => setConfirming(false)}>Cancel</button>
              <button className="primary" onClick={send}>Replace and send</button>
            </div>
          </div>
        )}
        {sending && (
          <>
            <div className="progress">
              <div style={{ width: `${progress ? (progress.done / progress.total) * 100 : 0}%` }} />
            </div>
            <p className="muted small">
              {!progress || progress.done < 8
                ? "Preparing the keyboard's memory. For many frames this can take up to a minute."
                : `Sending… ${Math.round((progress.done / progress.total) * 100)}%`}
            </p>
          </>
        )}
        {error && <p className="error">{error}</p>}
      </section>

      <section className="card">
        <div className="card-head">
          <h2>Library</h2>
          <button className="primary" onClick={importImage}>Add image or GIF…</button>
        </div>
        {designs.length === 0 && <p className="muted">No designs yet. Add a PNG, JPG, BMP or GIF.</p>}
        <div className="library">
          {designs.map((d) => (
            <DesignCard key={d.id} design={d} delayMs={shownDelay} onUse={choose} onChanged={reload} disabled={sending} />
          ))}
        </div>
      </section>

      {importing && (
        <ImportDialog
          path={importing.path} info={importing.info} onCancel={() => setImporting(null)}
          onDone={async () => {
            setImporting(null);
            await reload();
          }}
        />
      )}
    </div>
  );
}

function DesignCard({ design, delayMs, onUse, onChanged, disabled }: {
  design: Design; delayMs: number; onUse: (slot: Slot, id: string) => void; onChanged: () => void; disabled: boolean;
}) {
  const [hover, setHover] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [name, setName] = useState(design.name);

  return (
    <div className="design" onMouseEnter={() => setHover(true)} onMouseLeave={() => setHover(false)}>
      <Animation id={design.id} delayMs={delayMs} scale={0.75} playing={hover} />
      <input className="text name" value={name} onChange={(e) => setName(e.target.value)} maxLength={60}
        onBlur={() => name.trim() && name !== design.name && renameDesign(design.id, name).then(onChanged)} />
      <span className="muted small">{design.frameCount} {design.frameCount === 1 ? "frame" : "frames"}</span>
      {deleting ? (
        <div className="row">
          <span className="small">Delete?</span>
          <button onClick={() => deleteDesign(design.id).then(onChanged)}>Delete</button>
          <button onClick={() => setDeleting(false)}>Keep</button>
        </div>
      ) : (
        <div className="row">
          <button disabled={disabled} onClick={() => onUse("slot1", design.id)}>→ Slot 1</button>
          <button disabled={disabled} onClick={() => onUse("slot2", design.id)}>→ Slot 2</button>
          <button className="ghost" title="Delete" onClick={() => setDeleting(true)}>✕</button>
        </div>
      )}
    </div>
  );
}
