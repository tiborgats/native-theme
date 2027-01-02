// The cases of single controls: a button's icon, a box's title, the pop-up's
// and the combo box's room and arrow, the placeholder, segments, tokens,
// separators, ticks and the calendar.

import AppKit

/// A control's inside, its bezel's sides left out.
func inside(_ rect: CGRect) -> CGRect { rect.insetBy(dx: 6, dy: 3) }

/// A text's first ink group against the text as Core Text lays it: where the
/// text begins and ends, in points from the control's left side.
func textEnds(_ ink: Ink, _ line: TextLine, from x: CGFloat) -> (start: Double, end: Double) {
    (ink.left - line.before - Double(x), ink.right + line.after - Double(x))
}

@MainActor
func buttonIcon(_ run: Run) throws {
    run.table["method"] = .text(
        "NSButton(title:image:target:action:) \"Button\" with the system symbols star and square.fill, its defaults otherwise, at rest, highlight(true), isEnabled = false and with the key equivalent Return; the same button without an image and with the image alone; per source the groups of ink inside the button (its frame less 6 pt at the sides, 3 above and below) over its commonest pixel, two groups with 3 pt of empty columns between them: icon the first, title the second, gap_pt between their sides, gap_to_text_pt to the title's origin as Core Text lays it; title_start_by_width_pt the title's origin from the button's left side by its right side and its width, the groups left aside. "
            + stageMethod)
    let stage = Stage(run, width: 620, height: 260)
    var buttons: [(name: String, button: NSButton)] = []
    for (row, symbol) in ["star", "square.fill"].enumerated() {
        let image = try symbolImage(symbol)
        for (column, state) in ["rest", "pressed", "disabled", "default"].enumerated() {
            let button = NSButton(title: "Button", image: image, target: nil, action: nil)
            if state == "pressed" { button.highlight(true) }
            if state == "disabled" { button.isEnabled = false }
            if state == "default" { button.keyEquivalent = "\r" }
            button.sizeToFit()
            stage.add(button, 20 + CGFloat(column) * 145, 20 + CGFloat(row) * 50)
            buttons.append(("\(symbol.replacingOccurrences(of: ".", with: "_"))_\(state)", button))
        }
    }
    let image = try symbolImage("square.fill")
    let bare = NSButton(title: "Button", target: nil, action: nil)
    let alone = NSButton(image: image, target: nil, action: nil)
    for (column, pair) in [("title_alone", bare), ("image_alone", alone)].enumerated() {
        pair.1.sizeToFit()
        stage.add(pair.1, 20 + CGFloat(column) * 145, 120)
        buttons.append((pair.0, pair.1))
    }
    stage.show()
    let controls = run.table.sub("controls")
    for (name, button) in buttons {
        let t = controlTable(button, in: stage)
        t["image_position"] = .integer(Int(button.imagePosition.rawValue))
        t["image_hugs_title"] = .flag(button.imageHugsTitle)
        t["bezel_style"] = .integer(Int(button.bezelStyle.rawValue))
        if let image = button.image {
            t["image_size_pt_wh"] = sizeValue(image.size)
            t["image_alignment_rect_pt_xywh"] = rectValue(image.alignmentRect)
        }
        controls[name] = .table(t)
    }
    let line = TextLine("Button", bare.font ?? NSFont.systemFont(ofSize: 0))
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        let shots = stage.shoot(appearance, "all", t)
        for (name, button) in buttons {
            let frame = stage.place(button)
            for shot in shots {
                let s = t.sub(name).sub(shot.source)
                let region = shot.layer.box(inside(frame))
                let fill = shot.layer.commonest(region).pixel
                s["fill"] = .text(fill.hex)
                let groups = shot.layer.groups(region, over: fill, gap: 3)
                s["groups"] = .integer(groups.count)
                if name == "title_alone" {
                    if let title = groups.first { s["title"] = .table(title.table(from: frame.origin)) }
                    continue
                }
                if let last = groups.last, name != "image_alone" {
                    s["title_start_by_width_pt"] = .number(last.right + line.after - line.width - Double(frame.minX))
                }
                if let icon = groups.first { s["icon"] = .table(icon.table(from: frame.origin)) }
                if groups.count == 2 {
                    s["title"] = .table(groups[1].table(from: frame.origin))
                    s["gap_pt"] = .number(groups[1].left - groups[0].right)
                    s["gap_to_text_pt"] = .number(groups[1].left - line.before - groups[0].right)
                }
            }
        }
    }
}

@MainActor
func boxTitle(_ run: Run) throws {
    run.table["method"] = .text(
        "NSBox (its defaults; 220 x 80 pt) with the titles \"HHH\" and three full blocks, beside labels of \"HHH\" in the box's titleFont and in the system font; titleFont, titleRect, borderRect, the title cell's text colour; ink the title's over the ground round it. "
            + stageMethod)
    let stage = Stage(run, width: 500, height: 200)
    var boxes: [(name: String, box: NSBox)] = []
    for (column, pair) in [("letters", "HHH"), ("blocks", String(repeating: block, count: 3))].enumerated() {
        let box = NSBox(frame: CGRect(x: 0, y: 0, width: 220, height: 80))
        box.title = pair.1
        stage.add(box, 20 + CGFloat(column) * 240, 20)
        boxes.append((pair.0, box))
    }
    let asTitle = NSTextField(labelWithString: "HHH")
    asTitle.font = boxes[0].box.titleFont
    let asBody = NSTextField(labelWithString: "HHH")
    for (column, label) in [asTitle, asBody].enumerated() {
        label.sizeToFit()
        stage.add(label, 20 + CGFloat(column) * 240, 130)
    }
    stage.show()
    let box = boxes[0].box
    let reads = run.table.sub("box")
    reads["title_font"] = fontValue(box.titleFont)
    reads["system_font"] = fontValue(asBody.font)
    reads["title_position"] = .integer(Int(box.titlePosition.rawValue))
    reads["title_rect_pt_xywh"] = rectValue(stage.place(box.titleRect, of: box))
    reads["border_rect_pt_xywh"] = rectValue(stage.place(box.borderRect, of: box))
    reads["frame_pt_xywh"] = rectValue(stage.place(box))
    reads["content_view_margins_pt_wh"] = sizeValue(box.contentViewMargins)
    if let content = box.contentView { reads["content_frame_pt_xywh"] = rectValue(stage.place(content)) }
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        t["title_cell_text_color"] = colorValue((box.titleCell as? NSTextFieldCell)?.textColor, appearance)
        let shots = stage.shoot(appearance, "rest", t)
        for shot in shots {
            for (name, box) in boxes {
                let region = stage.place(box.titleRect, of: box)
                let ground = shot.layer.at(shot.layer.box(region).x1 + 2, shot.layer.box(region).y0 + 1)
                if let ink = shot.layer.ink(shot.layer.box(region), over: ground) {
                    t.sub(name)[shot.source] = .table(ink.table(from: stage.place(box).origin))
                } else {
                    run.fail("\(appearance) \(name) \(shot.source): no ink in the title's rectangle")
                }
            }
            for (name, label) in [("label_in_title_font", asTitle), ("label_in_system_font", asBody)] {
                let region = stage.place(label)
                let box = shot.layer.box(region)
                if let ink = shot.layer.ink(box, over: shot.layer.commonest(box).pixel) {
                    t.sub(name)[shot.source] = .table(ink.table(from: region.origin))
                }
            }
        }
    }
}

@MainActor
func popUpRoom(_ run: Run) throws {
    run.table["method"] = .text(
        "NSPopUpButton of one item, \"H\" one to ten times, sized to fit (pull_<n>: pullsDown with a first item of that title); clip_<width>: one 80, 120 and 160 pt wide whose item is 40 full blocks, lineBreakMode byClipping, so that its ink ends where the title's room does; per pop-up its width and the title's (Core Text's advance), width_less_text_pt; per source the groups of ink inside (frame less 2 pt at the sides, 3 above and below) over the pixel 5 pt from its left side at half its height, two groups with 3 pt of empty columns between them: the title and the arrow (on a button of its own where it has one); text_start_pt and text_end_pt the title's origin and end from the left side, text_end_to_arrow_pt, text_end_to_side_pt. "
            + stageMethod)
    let stage = Stage(run, width: 620, height: 420)
    var specimens: [(name: String, popUp: NSPopUpButton, text: String)] = []
    func make(_ name: String, _ text: String, pullsDown: Bool, width: CGFloat?, _ x: CGFloat, _ y: CGFloat) {
        let popUp = NSPopUpButton(frame: .zero, pullsDown: pullsDown)
        popUp.addItem(withTitle: text)
        popUp.sizeToFit()
        if let width {
            popUp.lineBreakMode = .byClipping
            popUp.setFrameSize(CGSize(width: width, height: popUp.frame.height))
        }
        stage.add(popUp, x, y)
        specimens.append((name, popUp, text))
    }
    for count in 1...10 {
        make("fit_\(count)", String(repeating: "H", count: count), pullsDown: false, width: nil, 20, 20 + CGFloat(count - 1) * 34)
    }
    for (row, count) in [1, 5, 10].enumerated() {
        make("pull_\(count)", String(repeating: "H", count: count), pullsDown: true, width: nil, 220, 20 + CGFloat(row) * 34)
    }
    for (row, width) in [80, 120, 160].enumerated() {
        make("clip_\(width)", String(repeating: block, count: 40), pullsDown: false, width: CGFloat(width), 420, 20 + CGFloat(row) * 34)
    }
    stage.show()
    let controls = run.table.sub("controls")
    for (name, popUp, text) in specimens {
        let t = controlTable(popUp, in: stage)
        let line = TextLine(text, popUp.font ?? NSFont.systemFont(ofSize: 0))
        t["text_width_pt"] = .number(line.width)
        t["width_less_text_pt"] = .number(Double(popUp.frame.width) - line.width)
        controls[name] = .table(t)
    }
    stage.eachAppearance { appearance, t in
        let shots = stage.shoot(appearance, "rest", t)
        for (name, popUp, text) in specimens {
            let frame = stage.place(popUp)
            let line = TextLine(text, popUp.font ?? NSFont.systemFont(ofSize: 0))
            for shot in shots {
                let layer = shot.layer
                let s = t.sub(name).sub(shot.source)
                let probe = layer.box(CGRect(x: frame.minX + 5, y: frame.midY, width: 1, height: 1))
                let ground = layer.at(probe.x0, probe.y0)
                s["ground"] = .text(ground.hex)
                let groups = layer.groups(layer.box(frame.insetBy(dx: 2, dy: 3)), over: ground, gap: 3)
                s["groups"] = .list(groups.map { .table($0.table(from: frame.origin)) })
                guard let title = groups.first else {
                    run.fail("\(appearance) \(name) \(shot.source): no ink")
                    continue
                }
                let clipped = name.hasPrefix("clip")
                let ends = textEnds(title, line, from: frame.minX)
                let start = clipped ? title.left - Double(frame.minX) : ends.start
                let end = clipped ? title.right - Double(frame.minX) : ends.end
                s["text_start_pt"] = .number(start)
                s["text_end_pt"] = .number(end)
                s["text_end_to_side_pt"] = .number(Double(frame.width) - end)
                if groups.count > 1, let arrow = groups.last {
                    s["text_end_to_arrow_pt"] = .number(arrow.left - Double(frame.minX) - end)
                    s["arrow_to_side_pt"] = .number(Double(frame.maxX) - arrow.right)
                }
            }
        }
    }
}

@MainActor
func comboArrow(_ run: Run) throws {
    run.table["method"] = .text(
        "three NSComboBox of two items, 140 pt wide, empty: rest, highlighted (NSControl.isHighlighted = true), disabled; held: the left button pressed on the first one's arrow by posted events and the window captured 0.5 s later, before its release, over the window and over the two backdrops; per source what lies in the last 28 pt of the field, its outer 3 pt left out, over the field's pixel at half its width: button where the arrow has a button of its own, mark the arrow, with the stroke a chevron of its area would have. "
            + stageMethod)
    let stage = Stage(run, width: 520, height: 120)
    var combos: [(name: String, combo: NSComboBox)] = []
    for (column, name) in ["rest", "highlighted", "disabled"].enumerated() {
        let combo = NSComboBox()
        combo.addItems(withObjectValues: ["One", "Two"])
        combo.sizeToFit()
        combo.setFrameSize(CGSize(width: 140, height: combo.frame.height))
        if name == "highlighted" { combo.isHighlighted = true }
        if name == "disabled" { combo.isEnabled = false }
        stage.add(combo, 20 + CGFloat(column) * 160, 20)
        combos.append((name, combo))
    }
    stage.show()
    let controls = run.table.sub("controls")
    for (name, combo) in combos {
        let t = controlTable(combo, in: stage)
        t["is_button_bordered"] = .flag(combo.isButtonBordered)
        controls[name] = .table(t)
    }
    func arrow(_ layer: Layer, _ combo: NSComboBox) -> Table {
        let frame = stage.place(combo)
        let middle = layer.box(CGRect(x: frame.midX, y: frame.midY, width: 1, height: 1))
        let region = CGRect(x: frame.maxX - 28, y: frame.minY + 3, width: 25, height: frame.height - 6)
        return markTable(layer, region, over: layer.at(middle.x0, middle.y0), origin: frame.origin)
    }
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        let shots = stage.shoot(appearance, "rest", t)
        for shot in shots {
            for (name, combo) in combos { t.sub(name)[shot.source] = .table(arrow(shot.layer, combo)) }
        }
        let combo = combos[0].combo
        let frame = stage.place(combo)
        let aim = CGPoint(x: frame.maxX - 11, y: frame.midY)
        @MainActor
        func held(_ file: String) throws -> Layer {
            let path = try stage.path(appearance, file)
            try stage.captureHeld(at: aim, to: path)
            return try stage.contentLayer(path)
        }
        run.attempt("\(appearance) held") {
            t.sub("held")["window_1x"] = .table(arrow(try held("held"), combo))
            let (layer, spread) = try stage.solved(appearance, "held", take: held)
            t.sub("held")["layer_spread"] = .number(spread)
            t.sub("held")["layer_1x"] = .table(arrow(layer, combo))
        }
        stage.window.makeFirstResponder(nil)
        makeKey(stage.window, run)
    }
}

@MainActor
func placeholder(_ run: Run) throws {
    run.table["method"] = .text(
        "NSComboBox and NSTextField (bezeled), 160 pt wide, empty, placeholderString \"Placeholder\" (letters) and three full blocks (blocks), enabled and disabled; ink what lies in the field (frame less 6 pt at the left, 3 above and below, 32 at the right) over its commonest pixel: the blocks' commonest pixel is the placeholder's colour without antialiasing. "
            + stageMethod)
    let stage = Stage(run, width: 720, height: 140)
    var fields: [(name: String, field: NSTextField)] = []
    for (row, kind) in ["combo_box", "text_field"].enumerated() {
        for (column, state) in ["letters", "blocks", "letters_disabled", "blocks_disabled"].enumerated() {
            let field: NSTextField = kind == "combo_box" ? NSComboBox() : NSTextField(string: "")
            field.placeholderString = state.hasPrefix("letters") ? "Placeholder" : String(repeating: block, count: 3)
            field.isEnabled = !state.hasSuffix("disabled")
            field.sizeToFit()
            field.setFrameSize(CGSize(width: 160, height: field.frame.height))
            stage.add(field, 20 + CGFloat(column) * 172, 20 + CGFloat(row) * 50)
            fields.append(("\(kind)_\(state)", field))
        }
    }
    stage.show()
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        let shots = stage.shoot(appearance, "rest", t)
        for (name, field) in fields {
            let frame = stage.place(field)
            let region = CGRect(x: frame.minX + 6, y: frame.minY + 3, width: frame.width - 38, height: frame.height - 6)
            for shot in shots {
                let box = shot.layer.box(region)
                let ground = shot.layer.commonest(box).pixel
                let s = t.sub(name).sub(shot.source)
                s["ground"] = .text(ground.hex)
                if let ink = shot.layer.ink(box, over: ground) {
                    s["ink"] = .table(ink.table(from: frame.origin))
                } else {
                    s["ink"] = .unavailable("nothing differs from the ground")
                }
            }
        }
    }
}

@MainActor
func segmentRoom(_ run: Run) throws {
    run.table["method"] = .text(
        "NSSegmentedControl(labels:trackingMode:target:action:), selectOne, of one, two and three segments all titled \"H\" one, five or ten times, sized to fit, the first segment selected, its defaults otherwise; text_width_pt Core Text's advance; a_segment_adds_pt the width of three less that of two; segment_less_text_pt that less the title's width; ends_add_pt the width of one segment less a_segment_adds_pt; height_less_line_pt the height less the font's line; per source the titles' ink, groups of 3 pt apart, over the segment's pixel 4 pt from the control's left side. "
            + stageMethod)
    let stage = Stage(run, width: 860, height: 180)
    var specimens: [(name: String, control: NSSegmentedControl, text: String)] = []
    for (row, letters) in [1, 5, 10].enumerated() {
        var x: CGFloat = 20
        for count in 1...3 {
            let text = String(repeating: "H", count: letters)
            let control = NSSegmentedControl(
                labels: [String](repeating: text, count: count), trackingMode: .selectOne, target: nil, action: nil)
            control.selectedSegment = 0
            control.sizeToFit()
            stage.add(control, x, 20 + CGFloat(row) * 45)
            x = (control.frame.maxX + 24).rounded()
            specimens.append(("letters_\(letters)_segments_\(count)", control, text))
        }
    }
    stage.show()
    let controls = run.table.sub("controls")
    var widths: [String: Double] = [:]
    for (name, control, text) in specimens {
        let t = controlTable(control, in: stage)
        t["segment_width_pt"] = num(control.width(forSegment: 0))
        t["segment_distribution"] = .integer(Int(control.segmentDistribution.rawValue))
        t["text_width_pt"] = .number(TextLine(text, control.font ?? NSFont.systemFont(ofSize: 0)).width)
        controls[name] = .table(t)
        widths[name] = Double(control.frame.width)
    }
    for letters in [1, 5, 10] {
        guard let one = widths["letters_\(letters)_segments_1"], let two = widths["letters_\(letters)_segments_2"],
            let three = widths["letters_\(letters)_segments_3"]
        else { continue }
        let font = specimens[0].control.font ?? NSFont.systemFont(ofSize: 0)
        let text = TextLine(String(repeating: "H", count: letters), font).width
        let t = run.table.sub("derived").sub("letters_\(letters)")
        t["text_width_pt"] = .number(text)
        t["a_segment_adds_pt"] = .number(three - two)
        t["segment_less_text_pt"] = .number(three - two - text)
        t["ends_add_pt"] = .number(one - (three - two))
        t["height_less_line_pt"] = num(specimens[0].control.frame.height - NSLayoutManager().defaultLineHeight(for: font))
    }
    stage.eachAppearance { appearance, t in
        let shots = stage.shoot(appearance, "rest", t)
        for (name, control, text) in specimens {
            let frame = stage.place(control)
            let line = TextLine(text, control.font ?? NSFont.systemFont(ofSize: 0))
            for shot in shots {
                let layer = shot.layer
                let probe = layer.box(CGRect(x: frame.minX + 4, y: frame.midY, width: 1, height: 1))
                // The first segment alone: the others' ground is the track.
                let first = CGRect(
                    x: frame.minX + 3, y: frame.minY + 4,
                    width: frame.width / CGFloat(control.segmentCount) - 6, height: frame.height - 8)
                let s = t.sub(name).sub(shot.source)
                let ground = layer.at(probe.x0, probe.y0)
                s["ground"] = .text(ground.hex)
                guard let title = layer.groups(layer.box(first), over: ground, gap: 3).first else {
                    s["title"] = .unavailable("nothing differs from the ground")
                    continue
                }
                let ends = textEnds(title, line, from: frame.minX)
                s["title"] = .table(title.table(from: frame.origin))
                s["text_start_pt"] = .number(ends.start)
                s["text_end_pt"] = .number(ends.end)
            }
        }
    }
}

@MainActor
func tokenRoom(_ run: Run) throws {
    run.table["method"] = .text(
        "NSTokenField, 200 pt wide, holding one token of \"H\" one, five and ten times, and two tokens of five, its defaults otherwise, not focused; per source each token (ink inside the field, its frame less 3 pt, over its commonest pixel, two tokens with 1 pt of empty columns between them) and the token's text (ink inside the token less 1.5 pt over the token's commonest pixel); token_less_text_pt the token's width less the text's advance, text_start_pt the text's origin from the token's left side, text_end_pt the token's right side from the text's end. "
            + stageMethod)
    let stage = Stage(run, width: 460, height: 120)
    var specimens: [(name: String, field: NSTokenField, text: String)] = []
    for (index, entry) in [("letters_1", 1, 1), ("letters_5", 5, 1), ("letters_10", 10, 1), ("two", 5, 2)].enumerated() {
        let field = NSTokenField()
        let text = String(repeating: "H", count: entry.1)
        field.objectValue = [String](repeating: text, count: entry.2)
        field.sizeToFit()
        field.setFrameSize(CGSize(width: 200, height: field.frame.height))
        stage.add(field, 20 + CGFloat(index % 2) * 220, 20 + CGFloat(index / 2) * 44)
        specimens.append((entry.0, field, text))
    }
    stage.show()
    let controls = run.table.sub("controls")
    for (name, field, text) in specimens {
        let t = controlTable(field, in: stage)
        t["token_style"] = .integer(Int(field.tokenStyle.rawValue))
        t["text_width_pt"] = .number(TextLine(text, field.font ?? NSFont.systemFont(ofSize: 0)).width)
        controls[name] = .table(t)
    }
    stage.eachAppearance { appearance, t in
        let shots = stage.shoot(appearance, "rest", t)
        for (name, field, text) in specimens {
            let frame = stage.place(field)
            let line = TextLine(text, field.font ?? NSFont.systemFont(ofSize: 0))
            for shot in shots {
                let layer = shot.layer
                let box = layer.box(frame.insetBy(dx: 3, dy: 3))
                let ground = layer.commonest(box).pixel
                let s = t.sub(name).sub(shot.source)
                s["ground"] = .text(ground.hex)
                let tokens = layer.groups(box, over: ground, gap: 1)
                if tokens.isEmpty { s["tokens"] = .unavailable("nothing differs from the ground") }
                for (index, token) in tokens.prefix(3).enumerated() {
                    let u = s.sub("token_\(index)")
                    u["box"] = .table(token.table(from: frame.origin))
                    let trim = Int((1.5 * layer.scale).rounded(.up))
                    let inner = Box(
                        x0: token.box.x0 + trim, y0: token.box.y0 + trim, x1: token.box.x1 - trim,
                        y1: token.box.y1 - trim)
                    let fill = layer.commonest(inner).pixel
                    u["fill"] = .text(fill.hex)
                    guard let ink = layer.ink(inner, over: fill) else { continue }
                    u["text"] = .table(ink.table(from: frame.origin))
                    u["token_less_text_pt"] = .number(token.right - token.left - line.width)
                    u["text_start_pt"] = .number(ink.left - line.before - token.left)
                    u["text_end_pt"] = .number(token.right - ink.right - line.after)
                }
            }
        }
    }
}

@MainActor
func separatorTicks(_ run: Run) throws {
    run.table["method"] = .text(
        "NSBox of the type separator, 120 pt long: level ones 1, 5 and 20 pt high, upright ones 1, 5 and 20 wide, each alone; one 120 pt long between two labels in a vertical and one 60 pt long in a horizontal NSStackView (its default spacing, its views' frames after layout); ink the line over the ground, from its box's top left. NSSlider 0 to 100 at 0, 200 pt wide, five ticks below or above, and none: the cell's barRect and knobRect, rectOfTickMark; per source the rows of ink in a strip 4 pt wide on the third tick and in one 12 pt to its right (the bar alone): bar_to_tick_pt between the bar's side and the tick's. "
            + stageMethod)
    let stage = Stage(run, width: 640, height: 330)
    var lines: [(name: String, box: NSBox)] = []
    func separator(_ size: CGSize) -> NSBox {
        let box = NSBox(frame: CGRect(origin: .zero, size: size))
        box.boxType = .separator
        return box
    }
    for (index, thick) in [1, 5, 20].enumerated() {
        let level = separator(CGSize(width: 120, height: thick))
        stage.add(level, 20, 20 + CGFloat(index) * 36)
        lines.append(("level_\(thick)", level))
        let upright = separator(CGSize(width: thick, height: 120))
        stage.add(upright, 180 + CGFloat(index) * 36, 20)
        lines.append(("upright_\(thick)", upright))
    }
    var stacks: [(name: String, stack: NSStackView)] = []
    let orientations: [(String, NSUserInterfaceLayoutOrientation)] = [
        ("level_in_stack", .vertical), ("upright_in_stack", .horizontal),
    ]
    for (name, orientation) in orientations {
        let box = separator(orientation == .vertical ? CGSize(width: 120, height: 5) : CGSize(width: 5, height: 60))
        let stack = NSStackView(views: [NSTextField(labelWithString: "Above"), box, NSTextField(labelWithString: "Below")])
        stack.orientation = orientation
        if orientation == .vertical {
            box.widthAnchor.constraint(equalToConstant: 120).isActive = true
        } else {
            box.heightAnchor.constraint(equalToConstant: 60).isActive = true
        }
        stack.setFrameSize(stack.fittingSize)
        stage.add(stack, orientation == .vertical ? 300 : 470, 20)
        stacks.append((name, stack))
        lines.append((name, box))
    }
    var sliders: [(name: String, slider: NSSlider)] = []
    for (index, name) in ["ticks_below", "ticks_above", "no_ticks"].enumerated() {
        let slider = NSSlider(value: 0, minValue: 0, maxValue: 100, target: nil, action: nil)
        if name != "no_ticks" {
            slider.numberOfTickMarks = 5
            slider.tickMarkPosition = name == "ticks_below" ? .below : .above
        }
        slider.sizeToFit()
        slider.setFrameSize(CGSize(width: 200, height: slider.frame.height))
        stage.add(slider, 20, 170 + CGFloat(index) * 50)
        sliders.append((name, slider))
    }
    stage.show()
    stage.content.layoutSubtreeIfNeeded()
    let reads = run.table.sub("separators")
    for (name, box) in lines {
        let t = reads.sub(name)
        t["frame_pt_xywh"] = rectValue(stage.place(box))
        t["intrinsic_pt_wh"] = sizeValue(box.intrinsicContentSize)
        t["fitting_pt_wh"] = sizeValue(box.fittingSize)
        t["alignment_insets_pt_tlbr"] = insetsValue(box.alignmentRectInsets)
    }
    for (name, stack) in stacks {
        let t = reads.sub(name)
        t["spacing_pt"] = num(stack.spacing)
        t["views_pt_xywh"] = .list(stack.arrangedSubviews.map { rectValue(stage.place($0)) })
    }
    let sliderReads = run.table.sub("sliders")
    for (name, slider) in sliders {
        let t = controlTable(slider, in: stage)
        if let cell = slider.cell as? NSSliderCell {
            t["bar_rect_pt_xywh"] = rectValue(stage.place(cell.barRect(flipped: slider.isFlipped), of: slider))
            t["knob_rect_pt_xywh"] = rectValue(stage.place(cell.knobRect(flipped: slider.isFlipped), of: slider))
        }
        t["tick_rects_pt_xywh"] = .list(
            (0..<slider.numberOfTickMarks).map { rectValue(stage.place(slider.rectOfTickMark(at: $0), of: slider)) })
        sliderReads[name] = .table(t)
    }
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        let shots = stage.shoot(appearance, "rest", t)
        for shot in shots {
            let layer = shot.layer
            for (name, box) in lines {
                let frame = stage.place(box)
                let region = frame.insetBy(dx: -3, dy: -3)
                let corner = layer.box(region)
                if let ink = layer.ink(corner, over: layer.at(corner.x0, corner.y0)) {
                    t.sub(name)[shot.source] = .table(ink.table(from: frame.origin))
                } else {
                    t.sub(name)[shot.source] = .unavailable("nothing differs from the ground")
                }
            }
            for (name, slider) in sliders {
                let frame = stage.place(slider)
                let tick = slider.numberOfTickMarks > 2
                    ? stage.place(slider.rectOfTickMark(at: 2), of: slider).midX : frame.midX
                let s = t.sub(name).sub(shot.source)
                func strip(_ x: CGFloat) -> Ink? {
                    let box = layer.box(CGRect(x: x - 2, y: frame.minY, width: 4, height: frame.height))
                    return layer.ink(box, over: layer.at(box.x0, box.y0))
                }
                func rows(_ ink: Ink) -> Value {
                    var runs: [Value] = []
                    for row in ink.rowRuns(gap: 0) {
                        let start = Double(row.start) / layer.scale
                        let end = Double(row.end) / layer.scale
                        runs.append(nums([start - Double(frame.minY), end - Double(frame.minY)]))
                    }
                    return .list(runs)
                }
                let bar = strip(tick + 12)
                let both = strip(tick)
                if let bar {
                    s["bar"] = .table(bar.table(from: CGPoint(x: tick, y: frame.minY)))
                    s["bar_rows_pt"] = rows(bar)
                }
                if let both {
                    s["on_the_tick"] = .table(both.table(from: CGPoint(x: tick, y: frame.minY)))
                    s["on_the_tick_rows_pt"] = rows(both)
                }
                guard slider.numberOfTickMarks > 0, let bar else { continue }
                let below = CGRect(x: tick - 2, y: CGFloat(bar.bottom) + 0.5, width: 4, height: frame.maxY - CGFloat(bar.bottom) - 0.5)
                let above = CGRect(x: tick - 2, y: frame.minY, width: 4, height: CGFloat(bar.top) - 0.5 - frame.minY)
                for (side, rect) in [("below", below), ("above", above)] {
                    let box = layer.box(rect)
                    let corner = layer.box(CGRect(x: tick + 8, y: rect.minY, width: 1, height: 1))
                    guard let ink = layer.ink(box, over: layer.at(corner.x0, corner.y0)) else { continue }
                    s["tick_\(side)"] = .table(ink.table(from: CGPoint(x: tick, y: frame.minY)))
                    s["bar_to_tick_pt"] = .number(side == "below" ? ink.top - bar.bottom : bar.top - ink.bottom)
                }
            }
        }
    }
}

@MainActor
func calendarCells(_ run: Run) throws {
    run.table["method"] = .text(
        "NSDatePicker, clockAndCalendar, yearMonthDay, the gregorian calendar in en_US: selected_other holds a day of this month five days from today, selected_today today, disabled the first disabled; per source the picker's rows of ink over its commonest pixel and in each its groups of ink (3 pt of empty columns between two): box_pt_xywh from the picker's top left, strongest the pixel farthest from what lies under it, fill the group's own ground where it has one (a marked day); column the nearest of the weekday letters' seven. The run's today, the selected day, the month's first weekday (1 Sunday) and its days stand in [dates]. "
            + stageMethod + "; here also render_4x")
    var calendar = Calendar(identifier: .gregorian)
    calendar.locale = Locale(identifier: "en_US")
    let today = Date()
    let day = calendar.component(.day, from: today)
    guard let other = calendar.date(byAdding: .day, value: day > 15 ? -5 : 5, to: today),
        let month = calendar.dateInterval(of: .month, for: today),
        let days = calendar.range(of: .day, in: .month, for: today)
    else { throw Failure("no dates") }
    let dates = run.table.sub("dates")
    dates["today"] = .integer(day)
    dates["selected_other"] = .integer(calendar.component(.day, from: other))
    dates["month"] = .integer(calendar.component(.month, from: today))
    dates["year"] = .integer(calendar.component(.year, from: today))
    dates["first_weekday_of_month"] = .integer(calendar.component(.weekday, from: month.start))
    dates["days_in_month"] = .integer(days.count)
    dates["calendar_first_weekday"] = .integer(calendar.firstWeekday)
    let stage = Stage(run, width: 640, height: 220)
    var pickers: [(name: String, picker: NSDatePicker)] = []
    for (column, entry) in [("selected_other", other), ("selected_today", today), ("disabled", other)].enumerated() {
        let picker = NSDatePicker()
        picker.datePickerStyle = .clockAndCalendar
        picker.datePickerElements = .yearMonthDay
        picker.calendar = calendar
        picker.locale = calendar.locale
        picker.dateValue = entry.1
        picker.isEnabled = entry.0 != "disabled"
        picker.sizeToFit()
        stage.add(picker, 20 + CGFloat(column) * 200, 20)
        pickers.append((entry.0, picker))
    }
    stage.show()
    let controls = run.table.sub("controls")
    for (name, picker) in pickers {
        let t = controlTable(picker, in: stage)
        t["draws_background"] = .flag(picker.drawsBackground)
        t["is_bezeled"] = .flag(picker.isBezeled)
        controls[name] = .table(t)
    }
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        for (name, picker) in pickers { t.sub(name)["text_color"] = colorValue(picker.textColor, appearance) }
        let shots = stage.shoot(appearance, "rest", t, scales: [1, 2, 4])
        for (name, picker) in pickers {
            let frame = stage.place(picker)
            for shot in shots {
                let layer = shot.layer
                let whole = layer.box(frame.insetBy(dx: 2, dy: 2))
                let ground = layer.commonest(whole).pixel
                let s = t.sub(name).sub(shot.source)
                s["ground"] = .text(ground.hex)
                guard let ink = layer.ink(whole, over: ground) else {
                    run.fail("\(appearance) \(name) \(shot.source): no ink")
                    continue
                }
                var centres: [Double] = []
                for (row, band) in ink.rowRuns(gap: 1).enumerated() {
                    let groups = layer.groups(
                        Box(x0: whole.x0, y0: band.start, x1: whole.x1, y1: band.end), over: ground, gap: 3)
                    func middle(_ group: Ink) -> Double { (group.left + group.right) / 2 }
                    if centres.isEmpty && groups.count == 7 { centres = groups.map { middle($0) } }
                    s["row_\(row)"] = .list(
                        groups.map { group -> Value in
                            let cell = Table()
                            cell["box_pt_xywh"] = group.boxValue(from: frame.origin)
                            let fill = layer.commonest(group.box)
                            if fill.pixel.distance(ground) > 3.0 / 255, fill.count * 4 > group.box.width * group.box.height,
                                let text = layer.ink(group.box, over: fill.pixel)
                            {
                                cell["fill"] = .text(fill.pixel.hex)
                                let trim = group.box.height / 4
                                let core = Box(
                                    x0: group.box.x0 + trim, y0: group.box.y0 + trim, x1: group.box.x1 - trim,
                                    y1: group.box.y1 - trim)
                                cell["strongest"] = .text((layer.ink(core, over: fill.pixel) ?? text).strongest.hex)
                            } else {
                                cell["strongest"] = .text(group.strongest.hex)
                            }
                            let at = middle(group)
                            if let nearest = centres.indices.min(by: { abs(centres[$0] - at) < abs(centres[$1] - at) }) {
                                cell["column"] = .integer(nearest)
                            }
                            return .table(cell)
                        })
                }
            }
        }
    }
}
