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

/** Groups shown folded, to keep the Changes list close. */
const FOLDED = ["Other", "More keys"];
const PICK_GROUPS = ["Media", "Layers", "Connection", "Lighting", "Screen", "Other", "More keys"];

export function KeymapTab({ status, onDirtyChange }: Props) {
  const link = status.state === "connected" ? status.link : null;
  const connected = link !== null;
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

  const show = useCallback((v: KeymapView) => {
    setView(v);
    setLabels((l) => ({ ...l, ...v.labels }));
    localStorage.setItem(CACHE, JSON.stringify(v));
  }, []);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const v = await readKeymap();
      show(v);
      if (v.originalJustSaved) setNotice("Saved a copy of this keymap as your Original, so you can always go back to it.");
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [show]);

  useEffect(() => {
    // Re-read when the link changes too (cable ↔ 2.4 GHz).
    if (link) load();
    else setView(null);
  }, [link, load]);

  useEffect(() => onDirtyChange(pending.size > 0), [pending, onDirtyChange]);

  const label = useCallback(
    (code: number) => labels[code] ?? `0x${code.toString(16).toUpperCase().padStart(4, "0")}`,
    [labels],
  );
  const locked = useMemo(() => new Set(view?.locked.map(posKey)), [view]);

  /** Assigns `code` to the selected key as a Pending Change, then deselects. */
  const assign = useCallback(
    (code: number) => {
      if (!view || !selected) return;
      const k = posKey(selected);
      setPending((p) => {
        const next = new Map(p);
        next.delete(k); // re-adding moves it to the end of the list
        if (view.layers[selected.layer][selected.row][selected.col] !== code) next.set(k, code);
        return next;
      });
      setSelected(null);
    },
    [view, selected],
  );

  // Press-to-assign: with a key selected, the next key pressed on the real keyboard is assigned.
  useEffect(() => {
    if (mode !== "edit" || !selected) return;
    const onDown = (e: KeyboardEvent) => {
      const usage = hidUsage(e.code);
      if (usage === null) return;
      e.preventDefault();
      assign(usage);
    };
    window.addEventListener("keydown", onDown);
    return () => window.removeEventListener("keydown", onDown);
  }, [mode, selected, assign]);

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
      show(await writeKeys(changes, allowNoFn));
      setPending(new Map());
      setLastApplied(undo);
      setNotice(`${changes.length} change${changes.length === 1 ? "" : "s"} written to the keyboard and checked.`);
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
    if (!lastApplied) return;
    setWriting(true);
    setError(null);
    try {
      show(await writeKeys(lastApplied, true));
      setLastApplied(null);
      setNotice("The last change was undone.");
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
        : `${changes.length} change${changes.length === 1 ? "" : "s"} from ${what} added to the list below. Check them, then accept.`,
    );
  };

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
          <h2>Connect the keyboard</h2>
          <p>Plug in its cable or its 2.4 GHz receiver to read and change the keymap. After the first read, the Key Tester works with no connection too.</p>
        </div>
      );
    }
    return (
      <div className="stack wide">
        <p className="note">{status.state === "bluetooth"
          ? `Connected via Bluetooth ${status.slot}: the keymap can't be changed over Bluetooth, so editing is off.`
          : "The keyboard isn't connected (cable or 2.4 GHz receiver), so editing is off."} The Key Tester uses the keymap read last time.</p>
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

  const keyName = (p: Pos) => {
    const k = view.layout.find((l) => l.row === p.row && l.col === p.col);
    const knob = knobTag(p.row, p.col);
    const base = k ? label(view.factoryBase[view.layout.indexOf(k)]) : `${p.row},${p.col}`;
    return knob ? `${knob} (${base})` : base;
  };
  const selectedTarget = selected
    ? (pending.get(posKey(selected)) ?? view.layers[selected.layer][selected.row][selected.col])
    : null;
  const onPickBoard = new Set(view.factoryBase);
  const pickGroups = PICK_GROUPS.map((g) => ({
    group: g,
    choices: view.picker.filter((c) => (g === "More keys" ? c.group === "Base" && !onPickBoard.has(c.code) : c.group === g)),
  })).filter((g) => g.choices.length > 0);
  const changes = [...pending];

  return (
    <div className="stack wide keymap">
      <div className="segmented">
        <button className={mode === "edit" ? "active" : ""} onClick={() => setMode("edit")}>Edit</button>
        <button className={mode === "test" ? "active" : ""} onClick={() => setMode("test")}>Test</button>
      </div>

      {notice && (
        <div className="note row">
          <span style={{ flex: 1 }}>{notice}</span>
          <button className="ghost" onClick={() => setNotice(null)}>Dismiss</button>
        </div>
      )}
      {error && <div className="error">{error}</div>}

      {mode === "test" ? (
        <KeyTester view={view} label={label} />
      ) : (
        <>
          <section className="card">
            <div className="card-head">
              <h2>Your keyboard</h2>
              <div className="segmented small">
                {LAYER_NAMES.map((n, i) => (
                  <button
                    key={n}
                    className={layer === i ? "active" : ""}
                    onClick={() => {
                      setLayer(i);
                      setSelected(null);
                    }}
                  >
                    {n}
                  </button>
                ))}
              </div>
            </div>
            <p className={selected ? "hint active" : "hint"}>
              {selected ? (
                <>
                  Changing <strong>{keyName(selected)}</strong>: press a key on your keyboard, or click one below.{" "}
                  <button className="link" onClick={() => setSelected(null)}>Cancel</button>
                </>
              ) : (
                "Click a key to change it."
              )}
            </p>
            <KeyboardDrawing
              view={view}
              render={(k) => {
                const pos = { layer, row: k.row, col: k.col };
                const key = posKey(pos);
                const code = pending.get(key) ?? view.layers[layer][k.row][k.col];
                const isLocked = locked.has(key);
                const isSelected = selected !== null && posKey(selected) === key;
                return {
                  className: ["key", pending.has(key) ? "pending" : "", isLocked ? "locked" : "", isSelected ? "selected" : ""].join(" "),
                  title: isLocked ? "Locked: " + label(code) + " is never changed by this app" : label(code),
                  onClick: isLocked ? undefined : () => setSelected(isSelected ? null : pos),
                  content: (
                    <>
                      <span className="key-label">{isLocked ? "🔒" : label(code)}</span>
                      {knobTag(k.row, k.col) && <span className="key-tag">{knobTag(k.row, k.col)}</span>}
                    </>
                  ),
                };
              }}
            />
          </section>

          <section className={selected ? "card" : "card dimmed"}>
            <h2>Pick a key</h2>
            <KeyboardDrawing
              view={view}
              render={(k) => {
                const code = view.factoryBase[view.layout.indexOf(k)];
                return {
                  className: ["key", selectedTarget === code ? "current" : ""].join(" "),
                  title: label(code),
                  onClick: selected ? () => assign(code) : undefined,
                  content: <span className="key-label">{label(code)}</span>,
                };
              }}
            />
            {pickGroups.map(({ group, choices }) => (
              <details key={group} className="picker-group" open={!FOLDED.includes(group)}>
                <summary>{group}</summary>
                <div className="picker">
                  {choices.map((c) => (
                    <button
                      key={c.code}
                      className={selectedTarget === c.code ? "active" : ""}
                      disabled={!selected}
                      onClick={() => assign(c.code)}
                    >
                      {c.label}
                    </button>
                  ))}
                </div>
              </details>
            ))}
          </section>

          <section className="card changes">
            <h2>{changes.length === 0 ? "No changes" : `${changes.length} change${changes.length === 1 ? "" : "s"}`}</h2>
            {changes.length > 0 && (
              <ul className="change-list">
                {changes.map(([k, code]) => {
                  const p = parsePosKey(k);
                  return (
                    <li key={k}>
                      <span>
                        {p.layer > 0 && <span className="muted">{LAYER_NAMES[p.layer]}: </span>}
                        {keyName(p)}
                        {p.layer > 0 || view.layers[p.layer][p.row][p.col] !== view.factoryBase[view.layout.findIndex((l) => l.row === p.row && l.col === p.col)]
                          ? <span className="muted"> (now {label(view.layers[p.layer][p.row][p.col])})</span>
                          : null}{" "}
                        → <strong>{label(code)}</strong>
                      </span>
                      <button
                        className="ghost"
                        title="Discard this change"
                        onClick={() =>
                          setPending((prev) => {
                            const n = new Map(prev);
                            n.delete(k);
                            return n;
                          })
                        }
                      >
                        ✕
                      </button>
                    </li>
                  );
                })}
              </ul>
            )}
            {confirmNoFn && (
              <div className="error">
                <p>
                  This removes the last Fn key on Normal. Without Fn you can't switch between cable, 2.4 GHz and Bluetooth or
                  change lighting from the keyboard until you fix it here over the cable.
                </p>
                <label className="row">
                  <input type="checkbox" checked={noFnOk} onChange={(e) => setNoFnOk(e.target.checked)} /> I know what I'm doing
                </label>
                <div className="modal-actions">
                  <button onClick={() => setConfirmNoFn(false)}>Cancel</button>
                  <button className="primary" disabled={!noFnOk} onClick={() => apply(true)}>Accept anyway</button>
                </div>
              </div>
            )}
            <div className="row">
              <button className="primary" disabled={changes.length === 0 || writing || !(status.state === "connected" && status.writable)} onClick={() => apply(false)}>
                {writing ? "Writing…" : `Accept ${changes.length} change${changes.length === 1 ? "" : "s"}`}
              </button>
              <button disabled={changes.length === 0 || writing} onClick={() => setPending(new Map())}>Discard</button>
            </div>
            <div className="row small more-actions">
              <button className="ghost" disabled={!lastApplied || writing || changes.length > 0} onClick={undoLast}>Undo last change</button>
              <button className="ghost" disabled={writing} onClick={() => stage(diffLayers(view, view.layers, view.original), "your Original keymap")}>
                Reset to Original…
              </button>
              <button className="ghost" disabled={writing} onClick={exportBackup}>Save backup…</button>
              <button className="ghost" disabled={writing} onClick={importBackup}>Load backup…</button>
              <button className="ghost" disabled={writing || loading} onClick={load}>Re-read</button>
            </div>
          </section>
        </>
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
