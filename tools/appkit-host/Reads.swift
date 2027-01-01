// What the cases read of fonts, texts, cells and colours.

import AppKit
import CoreText

/// The full block: a text of it has pixels no antialiasing touched, and sides
/// that are its glyphs' own.
let block = "\u{2588}"

@MainActor
func fontValue(_ font: NSFont?) -> Value {
    guard let font else { return .unavailable("the font is nil") }
    let t = Table()
    t["name"] = .text(font.fontName)
    t["size"] = num(font.pointSize)
    let traits = font.fontDescriptor.object(forKey: .traits) as? [NSFontDescriptor.TraitKey: Any]
    if let weight = traits?[.weight] as? NSNumber {
        t["weight_trait"] = .number(weight.doubleValue)
    } else {
        t["weight_trait"] = .unavailable("no weight trait")
    }
    t["cap_height"] = num(font.capHeight)
    t["line_height"] = num(NSLayoutManager().defaultLineHeight(for: font))
    return .table(t)
}

/// A line of text as Core Text lays it: its width, and its ink's left side
/// from its origin and right side from its end.
struct TextLine {
    let width: Double
    let before: Double
    let after: Double

    init(_ text: String, _ font: NSFont) {
        let line = CTLineCreateWithAttributedString(
            NSAttributedString(string: text, attributes: [.font: font]) as CFAttributedString)
        width = CTLineGetTypographicBounds(line, nil, nil, nil)
        let ink = CTLineGetBoundsWithOptions(line, .useGlyphPathBounds)
        before = Double(ink.minX)
        after = width - Double(ink.maxX)
    }
}

/// `color` resolved in the appearance, in sRGB.
@MainActor
func hex(_ color: NSColor, _ appearance: String) -> String {
    var text = "unavailable: no such appearance"
    guard let name = appearances.first(where: { $0.key == appearance })?.name else { return text }
    NSAppearance(named: name)?.performAsCurrentDrawingAppearance {
        if let rgb = color.usingColorSpace(.sRGB) {
            func byte(_ value: CGFloat) -> Int { Int((min(max(value, 0), 1) * 255).rounded()) }
            text = String(
                format: "#%02x%02x%02x%02x", byte(rgb.redComponent), byte(rgb.greenComponent),
                byte(rgb.blueComponent), byte(rgb.alphaComponent))
        } else {
            text = "unavailable: no sRGB components"
        }
    }
    return text
}

@MainActor
func colorValue(_ color: NSColor?, _ appearance: String) -> Value {
    guard let color else { return .unavailable("the color is nil") }
    return .text(hex(color, appearance))
}

/// The named colours a control's ink is compared with.
@MainActor
func namedColors(_ appearance: String) -> Table {
    let t = Table()
    let colors: [(String, NSColor)] = [
        ("labelColor", .labelColor), ("secondaryLabelColor", .secondaryLabelColor),
        ("tertiaryLabelColor", .tertiaryLabelColor), ("quaternaryLabelColor", .quaternaryLabelColor),
        ("controlTextColor", .controlTextColor), ("disabledControlTextColor", .disabledControlTextColor),
        ("placeholderTextColor", .placeholderTextColor), ("headerTextColor", .headerTextColor),
        ("separatorColor", .separatorColor), ("controlAccentColor", .controlAccentColor),
        ("selectedContentBackgroundColor", .selectedContentBackgroundColor),
        ("unemphasizedSelectedContentBackgroundColor", .unemphasizedSelectedContentBackgroundColor),
        ("alternateSelectedControlTextColor", .alternateSelectedControlTextColor),
        ("selectedControlTextColor", .selectedControlTextColor),
        ("windowBackgroundColor", .windowBackgroundColor),
    ]
    for (name, color) in colors { t[name] = .text(hex(color, appearance)) }
    return t
}

/// A control's sizes and its cell's rectangles for its bounds.
@MainActor
func controlTable(_ control: NSControl, in stage: Stage) -> Table {
    let t = Table()
    t["class"] = .text(String(describing: type(of: control)))
    t["frame_pt_xywh"] = rectValue(stage.place(control))
    t["intrinsic_pt_wh"] = sizeValue(control.intrinsicContentSize)
    t["alignment_insets_pt_tlbr"] = insetsValue(control.alignmentRectInsets)
    t["font"] = fontValue(control.font)
    if let cell = control.cell {
        t["cell_size_pt_wh"] = sizeValue(cell.cellSize)
        t["cell_title_rect_pt_xywh"] = rectValue(cell.titleRect(forBounds: control.bounds))
        t["cell_image_rect_pt_xywh"] = rectValue(cell.imageRect(forBounds: control.bounds))
        t["cell_drawing_rect_pt_xywh"] = rectValue(cell.drawingRect(forBounds: control.bounds))
    }
    return t
}

/// `symbol` as an image; a failure where the system has none.
func symbolImage(_ symbol: String) throws -> NSImage {
    guard let image = NSImage(systemSymbolName: symbol, accessibilityDescription: nil) else {
        throw Failure("no system symbol \(symbol)")
    }
    return image
}

/// The mark in `region`, a chevron on a button of its own or on the bare
/// ground: `button` what differs from the ground, `mark` what differs from the
/// button's fill where it has one.
@MainActor
func markTable(_ layer: Layer, _ region: CGRect, over ground: Pixel, origin: CGPoint) -> Table {
    let t = Table()
    t["ground"] = .text(ground.hex)
    guard let outer = layer.ink(layer.box(region), over: ground) else {
        t["mark"] = .unavailable("nothing differs from the ground")
        return t
    }
    var mark = outer
    let inset = Int((2 * layer.scale).rounded())
    let inner = Box(
        x0: outer.box.x0 + inset, y0: outer.box.y0 + inset, x1: outer.box.x1 - inset, y1: outer.box.y1 - inset)
    let fill = layer.commonest(inner)
    if !inner.isEmpty, fill.pixel.distance(ground) > 3.0 / 255, fill.count * 3 > inner.width * inner.height,
        let found = layer.ink(inner, over: fill.pixel)
    {
        t["button"] = .table(outer.table(from: origin))
        t["button_fill"] = .text(fill.pixel.hex)
        mark = found
    }
    let m = mark.table(from: origin)
    if let stroke = mark.chevronStroke { m["chevron_stroke_by_area_pt"] = .number(stroke) }
    t["mark"] = .table(m)
    return t
}
