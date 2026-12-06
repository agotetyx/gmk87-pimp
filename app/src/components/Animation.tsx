import { useEffect, useState } from "react";
import { SCREEN_H, SCREEN_W, framesOf } from "../lib/screen";

/** Plays a Design's Frames at the given delay. `scale` 1 is the Screen's real pixel size. */
export function Animation({ id, delayMs, scale = 1, playing = true }: { id: string | null; delayMs: number; scale?: number; playing?: boolean }) {
  const [frames, setFrames] = useState<string[]>([]);
  const [i, setI] = useState(0);

  useEffect(() => {
    setFrames([]);
    setI(0);
    if (!id) return;
    let live = true;
    framesOf(id).then((f) => live && setFrames(f)).catch(() => {});
    return () => {
      live = false;
    };
  }, [id]);

  useEffect(() => {
    if (!playing || frames.length < 2) return;
    const t = window.setInterval(() => setI((n) => (n + 1) % frames.length), Math.max(delayMs, 20));
    return () => window.clearInterval(t);
  }, [frames, delayMs, playing]);

  const style = { width: SCREEN_W * scale, height: SCREEN_H * scale };
  if (!id) return <div className="screen empty-screen" style={style}>Empty</div>;
  if (!frames.length) return <div className="screen" style={style} />;
  return <img className="screen" style={style} src={frames[i % frames.length]} alt="" draggable={false} />;
}
