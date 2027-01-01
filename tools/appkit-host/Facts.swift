// The cases that need no control: the named colours, the pointer, how a text
// is rendered, and known colours read back by every source.

import AppKit
import CoreText

@MainActor
func colorNames(_ run: Run) throws {
    run.table["method"] = .text(
        "NSColorList.availableColorLists with their keys, and every key of the list System resolved per appearance (performAsCurrentDrawingAppearance:, usingColorSpace: sRGB); class_colors the NSColor class properties for texts and the system's colours, likewise. Whether AppKit names a colour for a helper text, an error, a success, a warning or an information is answered by the list of names; the reader compares.")
    let lists = run.table.sub("lists")
    for list in NSColorList.availableColorLists {
        lists[list.name ?? "unnamed"] = .list(list.allKeys.map { Value.text($0) })
    }
    let classColors: [(String, NSColor)] = [
        ("textColor", .textColor), ("selectedTextColor", .selectedTextColor), ("textBackgroundColor", .textBackgroundColor),
        ("controlBackgroundColor", .controlBackgroundColor), ("controlColor", .controlColor), ("linkColor", .linkColor),
        ("gridColor", .gridColor), ("systemRed", .systemRed), ("systemOrange", .systemOrange),
        ("systemYellow", .systemYellow), ("systemGreen", .systemGreen), ("systemMint", .systemMint),
        ("systemTeal", .systemTeal), ("systemCyan", .systemCyan), ("systemBlue", .systemBlue),
        ("systemIndigo", .systemIndigo), ("systemPurple", .systemPurple), ("systemPink", .systemPink),
        ("systemBrown", .systemBrown), ("systemGray", .systemGray),
    ]
    let system = NSColorList(named: "System")
    if system == nil { run.fail("no colour list named System") }
    for appearance in appearances {
        let t = run.table.sub(appearance.key)
        let known = namedColors(appearance.key)
        for (name, color) in classColors { known[name] = .text(hex(color, appearance.key)) }
        t["class_colors"] = .table(known)
        guard let system else { continue }
        let s = t.sub("system_list")
        for key in system.allKeys { s[key] = colorValue(system.color(withKey: key), appearance.key) }
    }
}

@MainActor
func pointer(_ run: Run) throws {
    run.table["method"] = .text(
        "NSCursor.arrow and iBeam, and NSCursor.currentSystem with the application active: the image's size, the hot spot, each representation's size and pixels; the image drawn at 1 and 2 pixels a point (arrow-1x.png, ...) and its ink over nothing; mouseDriverCursorSize of com.apple.universalaccess, the Accessibility pane's pointer size, where it is set.")
    let key = "mouseDriverCursorSize"
    if let value = CFPreferencesCopyAppValue(key as CFString, "com.apple.universalaccess" as CFString) {
        run.table[key] = .text("\(value)")
    } else {
        run.table[key] = .unavailable("not set, or not readable")
    }
    let cursors: [(String, NSCursor?)] = [
        ("arrow", NSCursor.arrow), ("i_beam", NSCursor.iBeam), ("current_system", NSCursor.currentSystem),
    ]
    for (name, cursor) in cursors {
        guard let cursor else {
            run.table[name] = .unavailable("nil")
            continue
        }
        let t = run.table.sub(name)
        let image = cursor.image
        t["image_size_pt_wh"] = sizeValue(image.size)
        t["hot_spot_pt_xy"] = pointValue(cursor.hotSpot)
        t["representations"] = .list(
            image.representations.map { rep -> Value in
                let u = Table()
                u["class"] = .text(String(describing: type(of: rep)))
                u["size_pt_wh"] = sizeValue(rep.size)
                u["pixels_wh"] = .list([.integer(rep.pixelsWide), .integer(rep.pixelsHigh)])
                return .table(u)
            })
        for scale in [1, 2] {
            run.attempt("\(name) \(scale)x") {
                let view = NSImageView(image: image)
                view.imageScaling = .scaleNone
                view.frame = CGRect(origin: .zero, size: image.size)
                let layer = try drawOffscreen(view, view.bounds, scale: scale, to: "\(run.folder)/\(name)-\(scale)x.png")
                let whole = Box(x0: 0, y0: 0, x1: layer.width, y1: layer.height)
                if let ink = layer.ink(whole, over: .clear) { t["ink_\(scale)x"] = .table(ink.table(from: .zero)) }
            }
        }
    }
}

/// The upright stem of `l` in `font`, from its origin.
@MainActor
private func stem(_ font: NSFont) throws -> CGRect {
    let characters = Array("l".utf16)
    var glyphs = [CGGlyph](repeating: 0, count: characters.count)
    guard CTFontGetGlyphsForCharacters(font as CTFont, characters, &glyphs, characters.count),
        let path = CTFontCreatePathForGlyph(font as CTFont, glyphs[0], nil)
    else { throw Failure("no outline of l") }
    return path.boundingBoxOfPath
}

/// How much of each of `count` pixels from `first` on the span from `start`
/// to `end` covers.
private func covered(_ start: Double, _ end: Double, first: Int, count: Int) -> [Double] {
    (first..<(first + count)).map { pixel in max(0, min(end, Double(pixel + 1)) - max(start, Double(pixel))) }
}

/// `l` drawn by Core Text into a bitmap of 24 x 32 pixels at (8 + dx, 8 + dy)
/// from its bottom left.
private func drawnStem(_ font: NSFont, ink: CGColor, paper: CGColor?, smoothing: Bool?, dx: Double, dy: Double) throws -> Layer {
    guard let space = CGColorSpace(name: CGColorSpace.sRGB),
        let context = CGContext(
            data: nil, width: 24, height: 32, bitsPerComponent: 8, bytesPerRow: 0, space: space,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
    else { throw Failure("no bitmap context") }
    if let paper {
        context.setFillColor(paper)
        context.fill(CGRect(x: 0, y: 0, width: 24, height: 32))
    }
    if let smoothing { context.setShouldSmoothFonts(smoothing) }
    let attributes: [NSAttributedString.Key: Any] = [
        .font: font, NSAttributedString.Key(kCTForegroundColorAttributeName as String): ink,
    ]
    let line = CTLineCreateWithAttributedString(NSAttributedString(string: "l", attributes: attributes) as CFAttributedString)
    context.textPosition = CGPoint(x: 8 + dx, y: 8 + dy)
    CTLineDraw(line, context)
    return try Layer(context: context, scale: 1)
}

@MainActor
func textRendering(_ run: Run) throws {
    run.table["method"] = .text(
        "advances: per size the system font's pointSize, two texts' widths by Core Text and by NSAttributedString size, each divided by the size asked for, and an NSTextField label's fitting size: a font rounded to whole pixels gives 11.25 the widths of 11. stems: the letter l, whose outline is one upright bar (stem_pt_xywh from its origin), drawn by CTLineDraw into an sRGB bitmap of 1 pixel a point at the origin (8 + dx, 8 + dy), black and white on white, black and nothing, with the context's own font smoothing (default) and with setShouldSmoothFonts(false) (smoothing_off): row the share of ink in the pixels 6 to 13 of the row at half the bar's height, row_covered the share of each the outline covers; column the share in the pixels 4 to 21 from the bottom of the bar's darkest column, column_covered likewise: equal lists say that the coverage is laid as it is and nothing is hinted; a row that does not move with dx, or a column that does not with dy, that the position is rounded. labels: an NSTextField label of ten l in a window, at x + 0, 0.25, 0.5 and 0.75, per source row the alpha of the pixels of its row at half the bar's height from the label's left side, over the ground, a share of the text colour's; advance_pt and stem_pt_xywh say where each bar lies. "
            + stageMethod)
    let advances = run.table.sub("advances")
    for size in [11, 11.25, 11.5, 11.75, 12, 13] {
        let font = NSFont.systemFont(ofSize: CGFloat(size))
        let t = advances.sub("size_\(size)")
        t["font"] = fontValue(font)
        for (name, text) in [("letters", "HHHHHHHHHH"), ("sentence", "The quick brown fox jumps")] {
            let u = t.sub(name)
            let width = TextLine(text, font).width
            let laid = NSAttributedString(string: text, attributes: [.font: font]).size()
            let label = NSTextField(labelWithString: text)
            label.font = font
            u["core_text_width_pt"] = .number(width)
            u["core_text_width_by_size"] = .number(width / size)
            u["attributed_string_wh_pt"] = sizeValue(laid)
            u["label_fitting_pt_wh"] = sizeValue(label.fittingSize)
        }
    }
    let black = CGColor(srgbRed: 0, green: 0, blue: 0, alpha: 1)
    let white = CGColor(srgbRed: 1, green: 1, blue: 1, alpha: 1)
    let grounds: [(name: String, ink: CGColor, paper: CGColor?, share: (Pixel) -> Double)] = [
        ("black_on_white", black, white, { 1 - $0.g }), ("white_on_black", white, black, { $0.g }),
        ("black_on_nothing", black, nil, { $0.a }), ("white_on_nothing", white, nil, { $0.a }),
    ]
    let offsets: [(dx: Double, dy: Double)] = [
        (0, 0), (0.125, 0), (0.25, 0), (0.375, 0), (0.5, 0), (0.75, 0), (0, 0.25), (0, 0.5), (0, 0.75),
    ]
    for size in [11.0, 11.25, 13.0] {
        let font = NSFont.systemFont(ofSize: CGFloat(size))
        let bar = try stem(font)
        let t = run.table.sub("stems").sub("size_\(size)")
        t["stem_pt_xywh"] = rectValue(bar)
        for ground in grounds {
            for (mode, smoothing) in [("default", Bool?.none), ("smoothing_off", Bool?.some(false))] {
                for offset in offsets {
                    let layer = try drawnStem(
                        font, ink: ground.ink, paper: ground.paper, smoothing: smoothing, dx: offset.dx, dy: offset.dy)
                    let u = t.sub(ground.name).sub(mode).sub("at_\(offset.dx)_\(offset.dy)")
                    let left = 8 + offset.dx + Double(bar.minX)
                    let bottom = 8 + offset.dy + Double(bar.minY)
                    let middle = layer.height - 1 - Int(bottom + Double(bar.height) / 2)
                    let row = (6..<14).map { ground.share(layer.at($0, middle)) }
                    u["row"] = nums(row)
                    u["row_covered"] = nums(covered(left, left + Double(bar.width), first: 6, count: 8))
                    guard let darkest = row.indices.max(by: { row[$0] < row[$1] }) else { continue }
                    u["column"] = nums((4..<22).map { ground.share(layer.at(6 + darkest, layer.height - 1 - $0)) })
                    u["column_covered"] = nums(covered(bottom, bottom + Double(bar.height), first: 4, count: 18))
                }
            }
        }
    }
    let stage = Stage(run, width: 400, height: 160)
    var labels: [(name: String, label: NSTextField)] = []
    let text = String(repeating: "l", count: 10)
    for (row, part) in [0, 0.25, 0.5, 0.75].enumerated() {
        let label = NSTextField(labelWithString: text)
        label.sizeToFit()
        stage.add(label, 20 + CGFloat(part), 16 + CGFloat(row) * 30)
        labels.append(("offset_\(part)", label))
    }
    stage.show()
    let font = labels[0].label.font ?? NSFont.systemFont(ofSize: 0)
    let bar = try stem(font)
    let reads = run.table.sub("labels")
    reads["advance_pt"] = .number(TextLine("l", font).width)
    reads["stem_pt_xywh"] = rectValue(bar)
    for (name, label) in labels { reads.sub(name)["frame_pt_xywh"] = rectValue(stage.place(label)) }
    stage.eachAppearance { appearance, t in
        t["labelColor"] = .text(hex(.labelColor, appearance))
        let shots = stage.shoot(appearance, "rest", t)
        for (name, label) in labels {
            let frame = stage.place(label)
            for shot in shots {
                let box = shot.layer.box(frame)
                let ground = shot.layer.commonest(box).pixel
                let s = t.sub(name).sub(shot.source)
                guard let ink = shot.layer.ink(box, over: ground) else {
                    run.fail("\(appearance) \(name) \(shot.source): no ink")
                    continue
                }
                s["ink"] = .table(ink.table(from: frame.origin))
                let most = ink.strongest.distance(ground)
                let middle = (ink.box.y0 + ink.box.y1) / 2
                let first = Int((Double(frame.minX) * shot.layer.scale).rounded(.down))
                s["row_from_pixel"] = .integer(first)
                s["row"] = nums((first..<(first + Int(40 * shot.layer.scale))).map { shot.layer.at($0, middle).distance(ground) / most })
                s["rows"] = nums(ink.rows)
            }
        }
    }
}

@MainActor
func knownColors(_ run: Run) throws {
    run.table["method"] = .text(
        "four views 40 x 40 pt filled with known sRGB colours, read back by every source as their commonest pixel: what a source makes of a colour, to be read beside every other case's colours. "
            + stageMethod)
    let stage = Stage(run, width: 300, height: 100)
    let colors: [(String, NSColor)] = [
        ("336699ff", NSColor(srgbRed: 51.0 / 255, green: 102.0 / 255, blue: 153.0 / 255, alpha: 1)),
        ("ff0000ff", NSColor(srgbRed: 1, green: 0, blue: 0, alpha: 1)),
        ("808080ff", NSColor(srgbRed: 128.0 / 255, green: 128.0 / 255, blue: 128.0 / 255, alpha: 1)),
        ("00000080", NSColor(srgbRed: 0, green: 0, blue: 0, alpha: 128.0 / 255)),
    ]
    var views: [(String, GroundView)] = []
    for (column, entry) in colors.enumerated() {
        let view = GroundView(frame: CGRect(x: 0, y: 0, width: 40, height: 40))
        view.color = entry.1
        stage.add(view, 20 + CGFloat(column) * 60, 30)
        views.append((entry.0, view))
    }
    stage.show()
    stage.eachAppearance { appearance, t in
        for shot in stage.shoot(appearance, "rest", t) {
            for (name, view) in views {
                let box = shot.layer.box(stage.place(view).insetBy(dx: 5, dy: 5))
                t.sub("srgb_\(name)")[shot.source] = .text(shot.layer.commonest(box).pixel.hex)
            }
        }
    }
}
