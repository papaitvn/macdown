// Draws the Macdown app icon (1024x1024 PNG) with AppKit.
import AppKit

let out = CommandLine.arguments[1]
let size: CGFloat = 1024
let img = NSImage(size: NSSize(width: size, height: size))
img.lockFocus()
let ctx = NSGraphicsContext.current!.cgContext

// macOS squircle-ish tile with margin, per Big Sur icon grid
let inset: CGFloat = 100
let rect = CGRect(x: inset, y: inset, width: size - 2 * inset, height: size - 2 * inset)
let path = CGPath(roundedRect: rect, cornerWidth: 185, cornerHeight: 185, transform: nil)

ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: -14), blur: 34, color: NSColor.black.withAlphaComponent(0.28).cgColor)
ctx.addPath(path); ctx.setFillColor(NSColor.black.cgColor); ctx.fillPath()
ctx.restoreGState()

ctx.saveGState()
ctx.addPath(path); ctx.clip()
let grad = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(),
    colors: [NSColor(srgbRed: 0.33, green: 0.52, blue: 0.98, alpha: 1).cgColor,
             NSColor(srgbRed: 0.55, green: 0.36, blue: 0.94, alpha: 1).cgColor] as CFArray,
    locations: [0, 1])!
ctx.drawLinearGradient(grad, start: CGPoint(x: rect.minX, y: rect.maxY), end: CGPoint(x: rect.maxX, y: rect.minY), options: [])
// soft top highlight
let hl = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(),
    colors: [NSColor.white.withAlphaComponent(0.22).cgColor, NSColor.white.withAlphaComponent(0).cgColor] as CFArray,
    locations: [0, 1])!
ctx.drawLinearGradient(hl, start: CGPoint(x: 0, y: rect.maxY), end: CGPoint(x: 0, y: rect.midY), options: [])
ctx.restoreGState()

// "M" + down arrow
let para = NSMutableParagraphStyle(); para.alignment = .center
let font = NSFont.systemFont(ofSize: 430, weight: .heavy)
let attrs: [NSAttributedString.Key: Any] = [.font: font, .foregroundColor: NSColor.white, .paragraphStyle: para, .kern: -10]
let s = NSAttributedString(string: "M", attributes: attrs)
let th = s.size().height
s.draw(in: CGRect(x: inset - 95, y: (size - th) / 2 - 10, width: size - 2 * inset, height: th))

ctx.setStrokeColor(NSColor.white.cgColor)
ctx.setLineWidth(58); ctx.setLineCap(.round); ctx.setLineJoin(.round)
let ax: CGFloat = 712
ctx.move(to: CGPoint(x: ax, y: 640)); ctx.addLine(to: CGPoint(x: ax, y: 370)); ctx.strokePath()
ctx.move(to: CGPoint(x: ax - 92, y: 462)); ctx.addLine(to: CGPoint(x: ax, y: 362)); ctx.addLine(to: CGPoint(x: ax + 92, y: 462)); ctx.strokePath()
img.unlockFocus()

let rep = NSBitmapImageRep(data: img.tiffRepresentation!)!
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: out))
