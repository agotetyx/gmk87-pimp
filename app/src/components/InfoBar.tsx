/** A quiet status bar: "ⓘ title" with a second line of detail. */
export function InfoBar({ title, detail }: { title: string; detail?: string }) {
  return (
    <div className="info-bar" role="status">
      <span className="info-icon" aria-hidden>ⓘ</span>
      <div>
        {title}
        {detail && (
          <>
            <br />
            {detail}
          </>
        )}
      </div>
    </div>
  );
}

export const BLUETOOTH_DETAIL = "Settings can't be changed over Bluetooth. Use the 2.4 GHz receiver or a cable.";
