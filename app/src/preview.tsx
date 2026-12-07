// Dev-only: renders the app with a mocked keyboard (no Tauri), for layout checks in a browser.
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import ReactDOM from "react-dom/client";
import App from "./App";

mockWindows("main");
const view = await (await fetch("/.preview/view.json")).json();
mockIPC((cmd) => {
  if (cmd === "get_status")
    return { state: "connected", link: new URLSearchParams(location.search).get("link") ?? "cable", firmware: "V0112", viaProtocol: 11, writable: true, selectorRepaired: false, settings: null, lastClockSync: null, unstable: false, busy: false, upload: null, error: null };
  if (cmd === "read_keymap") return view;
  if (cmd === "plugin:event|listen") return 1;
  return null;
});
ReactDOM.createRoot(document.getElementById("root")!).render(<App />);
