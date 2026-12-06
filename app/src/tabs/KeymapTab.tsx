import { open, save } from "@tauri-apps/plugin-dialog";
import { type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { DeviceStatus } from "../lib/device";
import {
  type Change,
  type KeymapView,
  type Pos,
  diffLayers,
  fnCountAfter,
  knobTag,
  LAYER_NAMES,
  loadBackup,
  parsePosKey,
  posKey,
  readKeymap,
  saveBackup,
  writeKeys,
} from "../lib/keymap";
import { hidUsage } from "../lib/keytester";

const MAX_UNIT = 44;
/** The last keymap read, so the Key Tester also works when the keyboard is on 2.4 GHz or Bluetooth. */
const CACHE = "keymap-view";

function cachedView(): KeymapView | null {
  try {
    return JSON.parse(localStorage.getItem(CACHE) ?? "null");
  } catch {
    return null;
  }
}

interface Props {
  status: DeviceStatus;
  onDirtyChange: (dirty: boolean) => void;
}

export function KeymapTab({ status, onDirtyChange }: Props) {
  const connected = status.state === "connected";
  const [view, setView] = useState<KeymapView | null>(null);
  const [labels, setLabels] = useState<Record<string, string>>({});
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [mode, setMode] = useState<"edit" | "test">("edit");
  const [layer, setLayer] = useState(0);
  const [selected, setSelected] = useState<Pos | null>(null);
  const [pending, setPending] = useState<Map<string, number>>(new Map());
  const [lastApplied, setLastApplied] = useState<Change[] | null>(null);
  const [writing, setWriting] = useState(false);
  const [confirmNoFn, setConfirmNoFn] = useState(false);
  const [noFnOk, setNoFnOk] = useState(false);
  const [search, setSearch] = useState("");

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const v = await readKeymap();
      setView(v);
      localStorage.setItem(CACHE, JSON.stringify(v));
      setLabels((l) => ({ ...l, ...v.labels }));
      if (v.originalJustSaved) setNotice("Saved a copy of this keymap as your Original, so you can always go back to it.");
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (connected) load();
    else setView(null);
  }, [connected, load]);

  useEffect(() => onDirtyChange(pending.size > 0), [pending, onDirtyChange]);

  const label = (code: number) => labels[code] ?? `0x${code.toString(16).toUpperCase().padStart(4, "0")}`;
  const locked = useMemo(() => new Set(view?.locked.map(posKey)), [view]);

  const pick = (code: number) => {
    if (!view || !selected) return;
    const k = posKey(selected);
    const next = new Map(pending);
    if (view.layers[selected.layer][selected.row][selected.col] === code) next.delete(k);
    else next.set(k, code);
    setPending(next);
  };

  const apply = async (allowNoFn: boolean) => {
    if (!view) return;
    if (!allowNoFn && fnCountAfter(view, pending) === 0) {
      setConfirmNoFn(true);
      return;
    }
    const changes: Change[] = [...pending].map(([k, code]) => ({ pos: parsePosKey(k), code }));
    const undo: Change[] = changes.map((c) => ({ pos: c.pos, code: view.layers[c.pos.layer][c.pos.row][c.pos.col] }));
    setWriting(true);
    setError(null);
    try {
      const v = await writeKeys(changes, allowNoFn);
      setView(v);
      localStorage.setItem(CACHE, JSON.stringify(v));
      setLabels((l) => ({ ...l, ...v.labels }));
      setPending(new Map());
      setLastApplied(undo);
      setNotice(`${changes.length} key${changes.length === 1 ? "" : "s"} written and checked.`);
      setConfirmNoFn(false);
      setNoFnOk(false);
    } catch (e) {
      setError(String(e));
      load();
    } finally {
      setWriting(false);
    }
  };

  const undoLast = async () => {
    if (!view || !lastApplied) return;
    setWriting(true);
    setError(null);
    try {
      const v = await writeKeys(lastApplied, true);
      setView(v);
      localStorage.setItem(CACHE, JSON.stringify(v));
      setLastApplied(null);
      setNotice("The last Apply was undone.");
    } catch (e) {
      setError(String(e));
      load();
    } finally {
      setWriting(false);
    }
  };

  const stage = (changes: Change[], what: string) => {
    setPending(new Map(changes.map((c) => [posKey(c.pos), c.code])));
    setNotice(
      changes.length === 0
        ? `The keyboard already matches ${what}.`
        : `${changes.length} change${changes.length === 1 ? "" : "s"} from ${what} are ready. Check them, then press Apply.`,
    );
  };

  const resetToOriginal = () => view && stage(diffLayers(view, view.layers, view.original), "your Original keymap");

  const exportBackup = async () => {
    const path = await save({
      defaultPath: `gmk87-keymap-${new Date().toISOString().slice(0, 10)}.json`,
      filters: [{ name: "Keymap backup", extensions: ["json"] }],
    });
    if (!path) return;
    try {
      await saveBackup(path);
      setNotice(`Backup saved to ${path}`);
    } catch (e) {
      setError(String(e));
    }
  };

  const importBackup = async () => {
    if (!view) return;
    const path = await open({ multiple: false, filters: [{ name: "Keymap backup", extensions: ["json"] }] });
    if (typeof path !== "string") return;
    try {
      const b = await loadBackup(path, view.viaProtocol);
      setLabels((l) => ({ ...l, ...b.labels }));
      stage(diffLayers(view, view.layers, b.layers), "the backup");
    } catch (e) {
      setError(String(e));
    }
  };

  if (!connected) {
    const cached = cachedView();
    if (!cached) {
      return (
        <div className="empty">
          <h2>Connect the keyboard by cable</h2>
          <p>The keymap is read and changed over the cable. After the first read, the Key Tester works wirelessly too.</p>
        </div>
      );
    }
    return (
      <div className="stack wide">
        <p className="note">
          The keyboard isn't on the cable, so editing is off. The Key Tester uses the keymap read last time.
        </p>
        <KeyTester view={cached} label={(c) => cached.labels[c] ?? `0x${c.toString(16).toUpperCase().padStart(4, "0")}`} />
      </div>
    );
  }
  if (!view) {
    return (
      <div className="stack">
        {loading && <p className="muted">Reading the keymap…</p>}
        {error && (
          <div className="error">
            {error} <button onClick={load}>Try again</button>
          </div>
        )}
      </div>
    );
  }

  const choices = view.picker.filter((c) => c.label.toLowerCase().includes(search.trim().toLowerCase()));
  const groups = [...new Set(choices.map((c) => c.group))];
  const selCurrent = selected ? view.layers[selected.layer][selected.row][selected.col] : null;
  const selPending = selected ? pending.get(posKey(selected)) : undefined;

  return (
    <div className="stack wide">
      <div className="row keymap-toolbar">
        <div className="segmented">
          <button className={mode === "edit" ? "active" : ""} onClick={() => setMode("edit")}>Edit</button>
          <button className={mode === "test" ? "active" : ""} onClick={() => setMode("test")}>Test</button>
        </div>
        {mode === "edit" && (
          <div className="segmented">
            {LAYER_NAMES.map((n, i) => (
              <button key={n} className={layer === i ? "active" : ""} onClick={() => setLayer(i)}>
                {n}
              </button>
            ))}
          </div>
        )}
      </div>

      {notice && (
        <div className="note row">
          <span style={{ flex: 1 }}>{notice}</span>
          <button className="ghost" onClick={() => setNotice(null)}>Dismiss</button>
        </div>
      )}
      {error && <div className="error">{error}</div>}

      {mode === "edit" ? (
        <>
          <div className="card">
            <KeyboardDrawing
              view={view}
              render={(k) => {
                const pos = { layer, row: k.row, col: k.col };
                const key = posKey(pos);
                const code = pending.get(key) ?? view.layers[layer][k.row][k.col];
                const isLocked = locked.has(key);
                const cls = [
                  "key",
                  pending.has(key) ? "pending" : "",
                  isLocked ? "locked" : "",
                  selected && posKey(selected) === key ? "selected" : "",
                  !pending.has(key) && code !== view.original[layer][k.row][k.col] ? "changed" : "",
                ].join(" ");
                return {
                  className: cls,
                  title: isLocked ? "Locked: this key holds the keyboard's bootloader key" : label(code),
                  onClick: isLocked ? undefined : () => setSelected(pos),
                  content: (
                    <>
                      <span className="key-label">{isLocked ? "🔒" : label(code)}</span>
                      {knobTag(k.row, k.col) && <span className="key-tag">{knobTag(k.row, k.col)}</span>}
                    </>
                  ),
                };
              }}
            />
            <p className="muted small legend">
              <span className="legend-key pending" /> not applied yet <span className="legend-key changed" /> differs
              from your Original
            </p>
          </div>

          <div className="card apply-bar">
            <div className="row">
              <strong>{pending.size === 0 ? "No changes" : `${pending.size} change${pending.size === 1 ? "" : "s"}`}</strong>
              <button className="primary" disabled={pending.size === 0 || writing || !status.writable} onClick={() => apply(false)}>
                {writing ? "Writing…" : "Apply"}
              </button>
              <button disabled={pending.size === 0 || writing} onClick={() => setPending(new Map())}>Discard</button>
              <span style={{ flex: 1 }} />
              <button disabled={!lastApplied || writing || pending.size > 0} onClick={undoLast}>Undo last Apply</button>
            </div>
            {confirmNoFn && (
              <div className="error">
                <p>
                  This removes the last Fn key on Layer 0. Without Fn you can't switch between cable, 2.4 GHz and Bluetooth
                  or change lighting from the keyboard until you fix it here over the cable.
                </p>
                <label className="row">
                  <input type="checkbox" checked={noFnOk} onChange={(e) => setNoFnOk(e.target.checked)} /> I know what I'm
                  doing
                </label>
                <div className="modal-actions">
                  <button onClick={() => setConfirmNoFn(false)}>Cancel</button>
                  <button className="primary" disabled={!noFnOk} onClick={() => apply(true)}>Apply anyway</button>
                </div>
              </div>
            )}
            <div className="row small">
              <button className="ghost" onClick={resetToOriginal} disabled={writing}>Reset to Original…</button>
              <button className="ghost" onClick={exportBackup} disabled={writing}>Save backup…</button>
              <button className="ghost" onClick={importBackup} disabled={writing}>Load backup…</button>
              <button className="ghost" onClick={load} disabled={writing || loading}>Re-read</button>
            </div>
          </div>

          {selected && (
            <div className="card">
              <div className="card-head">
                <h2>
                  {LAYER_NAMES[selected.layer]} · {knobTag(selected.row, selected.col) ?? `key ${selected.row},${selected.col}`}
                </h2>
                <button className="ghost" onClick={() => setSelected(null)}>Close</button>
              </div>
              <p className="muted small">
                Now: <strong>{label(selCurrent!)}</strong>
                {selPending !== undefined && (
                  <>
                    {" "}→ <strong>{label(selPending)}</strong> (press Apply to write)
                  </>
                )}
                {selCurrent !== view.original[selected.layer][selected.row][selected.col] && (
                  <> · Original: {label(view.original[selected.layer][selected.row][selected.col])}</>
                )}
              </p>
              <input className="text" placeholder="Search keys" value={search} onChange={(e) => setSearch(e.target.value)} />
              {groups.map((g) => (
                <div key={g} className="picker-group">
                  <h3>{g}</h3>
                  <div className="picker">
                    {choices
                      .filter((c) => c.group === g)
                      .map((c) => (
                        <button
                          key={c.code}
                          className={(selPending ?? selCurrent) === c.code ? "active" : ""}
                          onClick={() => pick(c.code)}
                        >
                          {c.label}
                        </button>
                      ))}
                  </div>
                </div>
              ))}
            </div>
          )}
        </>
      ) : (
        <KeyTester view={view} label={label} />
      )}
    </div>
  );
}

interface KeyRender {
  className: string;
  title: string;
  onClick?: () => void;
  content: ReactNode;
}

/** The keyboard, scaled to fit the width it is given (never wider than 44 px per key). */
function KeyboardDrawing({ view, render }: { view: KeymapView; render: (k: KeymapView["layout"][number]) => KeyRender }) {
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const ro = new ResizeObserver(([e]) => setWidth(e.contentRect.width));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  const units = Math.max(...view.layout.map((k) => k.x + k.w));
  const rows = Math.max(...view.layout.map((k) => k.y + 1));
  const unit = Math.min(MAX_UNIT, width / units);
  const gap = Math.max(2, unit * 0.07);
  return (
    <div ref={ref} className="keyboard-fit">
      {width > 0 && (
        <div className="keyboard" style={{ width: units * unit, height: rows * unit, fontSize: Math.max(8, unit * 0.27) }}>
          {view.layout.map((k) => {
            const r = render(k);
            return (
              <button
                key={`${k.row},${k.col}`}
                className={r.className}
                title={r.title}
                onClick={r.onClick}
                style={{ left: k.x * unit, top: k.y * unit, width: k.w * unit - gap, height: unit - gap }}
              >
                {r.content}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}

/** Lights up the physical key that sent each key press, using the keymap to undo remaps. Sends nothing. */
function KeyTester({ view, label }: { view: KeymapView; label: (code: number) => string }) {
  const [down, setDown] = useState<Set<string>>(new Set());
  const [tested, setTested] = useState<Set<string>>(new Set());
  const [last, setLast] = useState<string | null>(null);
  const downRef = useRef(down);
  downRef.current = down;

  // Where each basic Keycode lives: Layer 0 first, then the others (keys reached with Fn).
  const where = useMemo(() => {
    const m = new Map<number, { key: string; layer: number }>();
    for (let layer = 0; layer < view.layers.length; layer++) {
      for (const k of view.layout) {
        const code = view.layers[layer][k.row][k.col];
        if (code <= 0xff && !m.has(code)) m.set(code, { key: `${k.row},${k.col}`, layer });
      }
    }
    return m;
  }, [view]);

  useEffect(() => {
    const onDown = (e: KeyboardEvent) => {
      e.preventDefault();
      const usage = hidUsage(e.code);
      const hit = usage === null ? undefined : where.get(usage);
      if (!hit) {
        setLast(`${e.code || e.key}: not on this keymap`);
        return;
      }
      setDown((d) => new Set(d).add(hit.key));
      setTested((t) => new Set(t).add(hit.key));
      const [row, col] = hit.key.split(",").map(Number);
      const physical = view.original[0][row][col];
      const sent = label(usage!);
      setLast(
        hit.layer > 0
          ? `${sent} (Fn layer ${hit.layer} of the ${label(view.layers[0][row][col])} key)`
          : physical !== usage
            ? `${sent} (from the key that was ${label(physical)} in your Original)`
            : sent,
      );
    };
    const onUp = (e: KeyboardEvent) => {
      const usage = hidUsage(e.code);
      const hit = usage === null ? undefined : where.get(usage);
      if (hit) setDown((d) => {
        const n = new Set(d);
        n.delete(hit.key);
        return n;
      });
    };
    const clear = () => setDown(new Set());
    window.addEventListener("keydown", onDown);
    window.addEventListener("keyup", onUp);
    window.addEventListener("blur", clear);
    return () => {
      window.removeEventListener("keydown", onDown);
      window.removeEventListener("keyup", onUp);
      window.removeEventListener("blur", clear);
    };
  }, [where, view, label]);

  return (
    <div className="card">
      <div className="card-head">
        <h2>Key Tester</h2>
        <button onClick={() => setTested(new Set())}>Reset</button>
      </div>
      <p className="muted small">
        Press keys to light them up. Tested keys stay tinted. Fn itself never shows (the keyboard keeps it to itself), and
        some shortcuts are taken by the system before they reach the app. Nothing is sent to the keyboard, so this works
        over cable, 2.4 GHz and Bluetooth.
      </p>
      <KeyboardDrawing
        view={view}
        render={(k) => {
          const key = `${k.row},${k.col}`;
          return {
            className: ["key", down.has(key) ? "down" : tested.has(key) ? "tested" : ""].join(" "),
            title: label(view.layers[0][k.row][k.col]),
            content: (
              <>
                <span className="key-label">{label(view.layers[0][k.row][k.col])}</span>
                {knobTag(k.row, k.col) && <span className="key-tag">{knobTag(k.row, k.col)}</span>}
              </>
            ),
          };
        }}
      />
      <p className="small">
        Last key: <strong>{last ?? "none yet"}</strong> · {tested.size}/{view.layout.length} tested
      </p>
    </div>
  );
}
