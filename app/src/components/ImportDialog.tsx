import { useEffect, useRef, useState } from "react";
import { Crop, Design, ImageInfo, MAX_FRAMES, SCREEN_H, SCREEN_W, coverCrop, createDesign } from "../lib/screen";

const EDITOR_W = 520;

/** Crop a picture to the Screen's shape, name it, and save it to the Library. */
export function ImportDialog({ path, info, onDone, onCancel }: {
  path: string; info: ImageInfo; onDone: (d: Design) => void; onCancel: () => void;
}) {
  const cover = coverCrop(info.width, info.height);
  const [zoom, setZoom] = useState(1);
  const [center, setCenter] = useState({ x: info.width / 2, y: info.height / 2 });
  const [name, setName] = useState(path.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, "") ?? "");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const drag = useRef<{ x: number; y: number; cx: number; cy: number } | null>(null);

  const scale = Math.min(EDITOR_W / info.width, 360 / info.height);
  const cw = cover.w / zoom;
  const ch = cover.h / zoom;
  const clamp = (c: { x: number; y: number }) => ({
    x: Math.min(Math.max(c.x, cw / 2), info.width - cw / 2),
    y: Math.min(Math.max(c.y, ch / 2), info.height - ch / 2),
  });
  const c = clamp(center);
  const crop: Crop = { x: Math.round(c.x - cw / 2), y: Math.round(c.y - ch / 2), w: Math.round(cw), h: Math.round(ch) };

  useEffect(() => setCenter((p) => clamp(p)), [zoom]); // eslint-disable-line react-hooks/exhaustive-deps

  const onPointerDown = (e: React.PointerEvent) => {
    (e.target as Element).setPointerCapture(e.pointerId);
    drag.current = { x: e.clientX, y: e.clientY, cx: c.x, cy: c.y };
  };
  const onPointerMove = (e: React.PointerEvent) => {
    if (!drag.current) return;
    const d = drag.current;
    setCenter(clamp({ x: d.cx + (e.clientX - d.x) / scale, y: d.cy + (e.clientY - d.y) / scale }));
  };
  const onPointerUp = () => (drag.current = null);

  const save = async () => {
    setSaving(true);
    setError(null);
    try {
      onDone(await createDesign(path, crop, name));
    } catch (e) {
      setError(String(e));
      setSaving(false);
    }
  };

  // Real-size preview: the cropped part of the (scaled-down) picture shown at 240×135.
  const previewScale = SCREEN_W / crop.w;
  const previewStyle = {
    width: SCREEN_W,
    height: SCREEN_H,
    backgroundImage: `url(${info.previewUrl})`,
    backgroundSize: `${info.width * previewScale}px ${info.height * previewScale}px`,
    backgroundPosition: `${-crop.x * previewScale}px ${-crop.y * previewScale}px`,
  };

  return (
    <div className="modal-backdrop">
      <div className="modal">
        <h2>Add to Library</h2>
        <div className="crop-editor" style={{ width: info.width * scale, height: info.height * scale }}>
          <img src={info.previewUrl} style={{ width: info.width * scale, height: info.height * scale }} alt="" draggable={false} />
          <div
            className="crop-rect"
            style={{ left: crop.x * scale, top: crop.y * scale, width: crop.w * scale, height: crop.h * scale }}
            onPointerDown={onPointerDown} onPointerMove={onPointerMove} onPointerUp={onPointerUp}
          />
        </div>
        <label className="slider">
          <span>Zoom</span>
          <span />
          <input type="range" min={1} max={4} step={0.05} value={zoom} onChange={(e) => setZoom(Number(e.target.value))} />
          <span className="value">{zoom.toFixed(1)}×</span>
        </label>
        <p className="muted small">Drag the box to choose what shows on the screen.</p>

        <div className="import-bottom">
          <div>
            <h3>Actual size</h3>
            <div className="screen" style={previewStyle} />
          </div>
          <div className="import-meta">
            <label className="row">
              Name <input className="text" value={name} onChange={(e) => setName(e.target.value)} maxLength={60} />
            </label>
            <p className="muted small">
              {info.width}×{info.height}
              {info.frameCount > 1 && ` · ${info.frameCount} frames · ${info.delayMs} ms each`}
            </p>
            {info.frameCount > MAX_FRAMES && (
              <p className="note small">
                The keyboard holds at most {MAX_FRAMES} frames, so {info.keptFrames} of the {info.frameCount} will be kept, spread evenly.
              </p>
            )}
          </div>
        </div>

        {error && <p className="error">{error}</p>}
        <div className="modal-actions">
          <button onClick={onCancel} disabled={saving}>Cancel</button>
          <button className="primary" onClick={save} disabled={saving}>{saving ? "Saving…" : "Save to Library"}</button>
        </div>
      </div>
    </div>
  );
}
