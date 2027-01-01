// The case of SwiftUI's DisclosureGroup: its content's inset, its header's
// room and its focus ring.

import AppKit
import SwiftUI

private let red = Pixel(r: 1, g: 0, b: 0, a: 1)
private let blue = Pixel(r: 0, g: 0, b: 1, a: 1)

/// A plain block of a colour, whose sides a picture shows exactly.
private struct Plain: View {
    let isBlue: Bool
    let width: CGFloat
    let height: CGFloat

    var body: some View {
        Rectangle()
            .fill(Color(.sRGB, red: isBlue ? 0 : 1, green: 0, blue: isBlue ? 1 : 0, opacity: 1))
            .frame(width: width, height: height)
    }
}

private struct TextGroup: View {
    let isOpen: Bool

    var body: some View {
        DisclosureGroup(isExpanded: .constant(isOpen)) {
            Plain(isBlue: false, width: 40, height: 12)
        } label: {
            Text("HHH")
        }
        .frame(width: 180)
    }
}

private struct BlockGroup: View {
    let isOpen: Bool
    let height: CGFloat

    var body: some View {
        DisclosureGroup(isExpanded: .constant(isOpen)) {
            Plain(isBlue: false, width: 40, height: 12)
        } label: {
            Plain(isBlue: true, width: 60, height: height)
        }
        .frame(width: 180)
    }
}

extension Layer {
    /// The pixels of `box` nearer to `colour` than three tenths: a plain block's.
    func block(_ box: Box, of colour: Pixel) -> Box? {
        var found: Box?
        for y in box.y0..<max(box.y0, box.y1) {
            for x in box.x0..<max(box.x0, box.x1) where at(x, y).distance(colour) < 0.3 {
                if let old = found {
                    found = Box(x0: min(old.x0, x), y0: min(old.y0, y), x1: max(old.x1, x + 1), y1: max(old.y1, y + 1))
                } else {
                    found = Box(x0: x, y0: y, x1: x + 1, y1: y + 1)
                }
            }
        }
        return found
    }
}

@MainActor
func expander(_ run: Run) throws {
    run.table["method"] = .text(
        "SwiftUI's DisclosureGroup(isExpanded:content:label:), bound to a constant, 180 pt wide, each in an NSHostingView of its fittingSize: text_<open|closed> with Text(\"HHH\") as its label, block_<8|16|30>_<open|closed> with a blue block 60 pt wide and that high; the content a red block of 40 x 12 pt. Per source: label the label's ink (of the text) or block, content the red block, arrow the ink left of the label with the stroke a chevron of its area would have, each from the host view's top left; content_from_label_pt the content's left side less the label's (the text's origin), content_from_arrow_pt less the arrow's, arrow_gap_pt from the arrow to the label, label_to_content_pt from the label's bottom to the content's top; header: per label height what the closed group's height adds to it. focus: first the first responder's class as the window comes up, then per press of Tab (key events sent to the application) the first responder's class and frame, and per group what differs from the picture at rest (window_1x and render_2x): its box from the host view's top left, strongest the pixel that differs most, commonest the one most of them have; the run has AppleKeyboardUIMode 2 set by its job (keyboard navigation). "
            + stageMethod)
    let stage = Stage(run, width: 660, height: 300)
    var groups: [(name: String, view: NSView, height: CGFloat?)] = []
    func add(_ name: String, _ view: NSView, _ height: CGFloat?, _ x: CGFloat, _ y: CGFloat) {
        view.setFrameSize(view.fittingSize)
        stage.add(view, x, y)
        groups.append((name, view, height))
    }
    add("text_open", NSHostingView(rootView: TextGroup(isOpen: true)), nil, 20, 20)
    add("text_closed", NSHostingView(rootView: TextGroup(isOpen: false)), nil, 20, 120)
    for (column, height) in [CGFloat(16), 30].enumerated() {
        let x = 230 + CGFloat(column) * 210
        add("block_\(Int(height))_open", NSHostingView(rootView: BlockGroup(isOpen: true, height: height)), height, x, 20)
        add("block_\(Int(height))_closed", NSHostingView(rootView: BlockGroup(isOpen: false, height: height)), height, x, 120)
    }
    add("block_8_open", NSHostingView(rootView: BlockGroup(isOpen: true, height: 8)), 8, 20, 200)
    add("block_8_closed", NSHostingView(rootView: BlockGroup(isOpen: false, height: 8)), 8, 230, 200)
    stage.show()
    pump(0.5)
    let reads = run.table.sub("groups")
    for (name, view, height) in groups {
        let t = reads.sub(name)
        t["frame_pt_xywh"] = rectValue(stage.place(view))
        t["fitting_pt_wh"] = sizeValue(view.fittingSize)
        t["views"] = .list(
            viewsBelow(view, in: stage.window).prefix(20).map { entry -> Value in
                let u = Table()
                u["class"] = .text(String(describing: type(of: entry.view)))
                u["frame_in_window_pt_xywh"] = rectValue(entry.frame)
                return .table(u)
            })
        if let height, name.hasSuffix("closed") {
            run.table.sub("header")["label_\(Int(height))_adds_pt"] = num(view.fittingSize.height - height)
        }
    }
    let line = TextLine("HHH", NSFont.systemFont(ofSize: NSFont.systemFontSize))
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        stage.window.makeFirstResponder(nil)
        let shots = stage.shoot(appearance, "rest", t)
        for (name, view, height) in groups {
            let frame = stage.place(view)
            for shot in shots {
                let layer = shot.layer
                let s = t.sub(name).sub(shot.source)
                let whole = layer.box(frame)
                let ground = layer.at(whole.x1 - 2, whole.y0 + 1)
                s["ground"] = .text(ground.hex)
                let content = layer.block(whole, of: red)
                // The arrow and the label lie above the content, side by side.
                let header = Box(x0: whole.x0, y0: whole.y0, x1: whole.x1, y1: content?.y0 ?? whole.y1)
                func points(_ pixel: Int) -> Double { Double(pixel) / layer.scale }
                var labelLeft: Double?
                var labelBottom: Double?
                var arrow: Ink?
                if height == nil {
                    let found = layer.groups(header, over: ground, gap: 3)
                    if found.count >= 2 {
                        arrow = found[0]
                        s["label"] = .table(found[1].table(from: frame.origin))
                        labelLeft = found[1].left - line.before
                        labelBottom = found[1].bottom
                    }
                } else if let label = layer.block(header, of: blue) {
                    s["label"] = nums([
                        points(label.x0) - Double(frame.minX), points(label.y0) - Double(frame.minY),
                        points(label.width), points(label.height),
                    ])
                    labelLeft = points(label.x0)
                    labelBottom = points(label.y1)
                    arrow = layer.ink(Box(x0: header.x0, y0: header.y0, x1: label.x0 - 1, y1: header.y1), over: ground)
                }
                if let arrow {
                    let a = arrow.table(from: frame.origin)
                    if let stroke = arrow.chevronStroke { a["chevron_stroke_by_area_pt"] = .number(stroke) }
                    s["arrow"] = .table(a)
                    if let labelLeft { s["arrow_gap_pt"] = .number(labelLeft - arrow.right) }
                }
                guard let content else { continue }
                s["content"] = nums([
                    points(content.x0) - Double(frame.minX), points(content.y0) - Double(frame.minY),
                    points(content.width), points(content.height),
                ])
                if let labelLeft { s["content_from_label_pt"] = .number(points(content.x0) - labelLeft) }
                if let arrow { s["content_from_arrow_pt"] = .number(points(content.x0) - arrow.left) }
                if let labelBottom { s["label_to_content_pt"] = .number(points(content.y0) - labelBottom) }
            }
        }
        let f = t.sub("focus")
        f["isFullKeyboardAccessEnabled"] = .flag(NSApp.isFullKeyboardAccessEnabled)
        f["first_responder_at_rest"] = .text(stage.window.firstResponder.map { String(describing: type(of: $0)) } ?? "none")
        for press in 1...4 {
            sendTab(stage.window)
            pump(0.4)
            let u = f.sub("tab_\(press)")
            if let responder = stage.window.firstResponder {
                u["first_responder"] = .text(String(describing: type(of: responder)))
                if let view = responder as? NSView { u["first_responder_frame_pt_xywh"] = rectValue(stage.place(view)) }
            }
            let now = stage.shoot(appearance, "tab-\(press)", u, scales: [2], solve: false)
            for shot in now {
                guard let before = shots.first(where: { $0.source == shot.source })?.layer else { continue }
                for (name, view, _) in groups {
                    let frame = stage.place(view)
                    let box = shot.layer.box(frame.insetBy(dx: -8, dy: -8))
                    if let found = changed(before, shot.layer, box, from: frame.origin) {
                        u.sub(name)[shot.source] = .table(found)
                    }
                }
            }
        }
        stage.window.makeFirstResponder(nil)
    }
}

/// The pixels of `box` that are not as they were `before`, by more than 5
/// bytes; nil where none is.
private func changed(_ before: Layer, _ now: Layer, _ box: Box, from origin: CGPoint) -> Table? {
    guard before.width == now.width, before.height == now.height else { return nil }
    var found: Box?
    var count = 0
    var farthest = 0.0
    var strongest = Pixel.clear
    var colours: [String: Int] = [:]
    for y in box.y0..<max(box.y0, box.y1) {
        for x in box.x0..<max(box.x0, box.x1) {
            let pixel = now.at(x, y)
            let distance = pixel.distance(before.at(x, y))
            guard distance > 5.0 / 255 else { continue }
            count += 1
            colours[pixel.hex, default: 0] += 1
            if distance > farthest {
                farthest = distance
                strongest = pixel
            }
            let old = found ?? Box(x0: x, y0: y, x1: x + 1, y1: y + 1)
            found = Box(x0: min(old.x0, x), y0: min(old.y0, y), x1: max(old.x1, x + 1), y1: max(old.y1, y + 1))
        }
    }
    guard let found else { return nil }
    let t = Table()
    let x = Double(found.x0) / now.scale - Double(origin.x)
    let y = Double(found.y0) / now.scale - Double(origin.y)
    t["box_pt_xywh"] = nums([x, y, Double(found.width) / now.scale, Double(found.height) / now.scale])
    t["strongest"] = .text(strongest.hex)
    if let commonest = colours.max(by: { $0.value < $1.value }) { t["commonest"] = .text(commonest.key) }
    t["pixels"] = .integer(count)
    return t
}

/// Tab (virtual key 48) down and up, sent to `window` through the
/// application's own queue.
@MainActor
private func sendTab(_ window: NSWindow) {
    for type in [NSEvent.EventType.keyDown, .keyUp] {
        let event = NSEvent.keyEvent(
            with: type, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
            windowNumber: window.windowNumber, context: nil, characters: "\t", charactersIgnoringModifiers: "\t",
            isARepeat: false, keyCode: 48)
        if let event { NSApp.postEvent(event, atStart: false) }
    }
}
