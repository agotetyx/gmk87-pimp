// Draws the app icon (1024×1024 PNG): a keycap on a purple tile. Run:
//   swift app/src-tauri/icons/source/make_icon.swift app/src-tauri/icons/source/icon-1024.png
import AppKit

let size: CGFloat = 1024
let out = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "icon-1024.png"
let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(size), pixelsHigh: Int(size), bitsPerSample: 8,
                           samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)

// Tile (macOS-style inset rounded square).
let tile = NSRect(x: 100, y: 100, width: 824, height: 824)
let tilePath = NSBezierPath(roundedRect: tile, xRadius: 185, yRadius: 185)
NSGradient(starting: NSColor(red: 0.55, green: 0.36, blue: 0.97, alpha: 1), ending: NSColor(red: 0.25, green: 0.16, blue: 0.62, alpha: 1))!
    .draw(in: tilePath, angle: -90)

// Keycap: skirt, then top face.
let skirt = NSRect(x: 262, y: 250, width: 500, height: 500)
NSColor(white: 0.12, alpha: 0.35).setFill()
NSBezierPath(roundedRect: skirt.offsetBy(dx: 0, dy: -22), xRadius: 90, yRadius: 90).fill()
NSColor(red: 0.90, green: 0.89, blue: 0.98, alpha: 1).setFill()
NSBezierPath(roundedRect: skirt, xRadius: 90, yRadius: 90).fill()
let top = NSRect(x: 322, y: 330, width: 380, height: 380)
NSGradient(starting: .white, ending: NSColor(red: 0.93, green: 0.92, blue: 1.0, alpha: 1))!
    .draw(in: NSBezierPath(roundedRect: top, xRadius: 60, yRadius: 60), angle: -90)

// Legend.
let para = NSMutableParagraphStyle(); para.alignment = .center
let attrs: [NSAttributedString.Key: Any] = [
    .font: NSFont.systemFont(ofSize: 210, weight: .heavy),
    .foregroundColor: NSColor(red: 0.30, green: 0.19, blue: 0.72, alpha: 1),
    .paragraphStyle: para,
]
("87" as NSString).draw(in: NSRect(x: 322, y: 405, width: 380, height: 230), withAttributes: attrs)

NSGraphicsContext.current = nil
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: out))
print("wrote \(out)")
