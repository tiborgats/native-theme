// The case of a tool bar's insets, a titled button's room and a separator
// item.

import AppKit

/// A tool bar's items, made beforehand.
@MainActor
final class Items: NSObject, NSToolbarDelegate {
    private let order: [NSToolbarItem.Identifier]
    private let made: [NSToolbarItem.Identifier: NSToolbarItem]
    private(set) var asked: [String] = []

    init(order: [NSToolbarItem.Identifier], made: [NSToolbarItem.Identifier: NSToolbarItem]) {
        self.order = order
        self.made = made
        super.init()
    }

    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] { order }
    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] { order }
    func toolbar(
        _ toolbar: NSToolbar, itemForItemIdentifier itemIdentifier: NSToolbarItem.Identifier,
        willBeInsertedIntoToolbar flag: Bool
    ) -> NSToolbarItem? {
        asked.append(itemIdentifier.rawValue)
        return made[itemIdentifier]
    }
}

/// The views of `root`'s subtree, depth first, each with its frame in points
/// from the window's top left.
@MainActor
func viewsBelow(_ root: NSView, in window: NSWindow) -> [(view: NSView, frame: CGRect, depth: Int)] {
    var found: [(view: NSView, frame: CGRect, depth: Int)] = []
    func visit(_ view: NSView, _ depth: Int) {
        let inWindow = view.convert(view.bounds, to: nil)
        let frame = CGRect(
            x: inWindow.minX, y: window.frame.height - inWindow.maxY, width: inWindow.width, height: inWindow.height)
        found.append((view, frame, depth))
        if depth < 12 { for child in view.subviews { visit(child, depth + 1) } }
    }
    visit(root, 0)
    return found
}

@MainActor
func toolbarRoom(_ run: Run) throws {
    run.table["method"] = .text(
        "a titled window 760 pt wide, its title hidden, with an NSToolbar (displayMode iconOnly) of, in order, a button \"H\", a button of five \"H\", the separator item (the identifier NSToolbarSeparatorItem), a button of ten \"H\", a flexible space and a button \"HHH\", per NSWindow.ToolbarStyle expanded, unified and unifiedCompact; items_system: each button an NSToolbarItem with a title and isBordered, no image; items_view: each an NSButton of the bezel style toolbar as the item's view; items the identifiers the tool bar then holds, asked those its delegate was asked for. views the window's views of the tool bar by class and frame (x, y, width, height from the window's top left), a button's with its title. buttons per title: its frame, text_width_pt Core Text's advance in the button's font, side_room_pt half of what the width adds to it; first_inset_pt and last_inset_pt from the window's sides to the first and the last button's frames; standard_buttons_end_pt the zoom button's right side. Per appearance window_1x (<style>-<kind>.png, the whole window at the screen's scale) and render_2x (the window's frame view drawn with cacheDisplayInRect:): columns the groups of ink, 1 pt apart, of the tool bar's rows (the last button's, else the whole title and tool bar's) over the pixel at 0.65 of the window's width, in the flexible space, each [left, top, right, bottom, strongest]: a line between two buttons is a group between theirs.")
    let styles: [(String, NSWindow.ToolbarStyle)] = [
        ("expanded", .expanded), ("unified", .unified), ("unified_compact", .unifiedCompact),
    ]
    for (styleName, style) in styles {
        for kind in ["items_system", "items_view"] {
            run.attempt("\(styleName) \(kind)") { try toolbarWindow(run, styleName, style, kind) }
            run.save()
        }
    }
}

@MainActor
private func toolbarWindow(_ run: Run, _ styleName: String, _ style: NSWindow.ToolbarStyle, _ kind: String) throws {
    let titles = ["H", "HHHHH", "HHHHHHHHHH", "HHH"]
    var made: [NSToolbarItem.Identifier: NSToolbarItem] = [:]
    for title in titles {
        let identifier = NSToolbarItem.Identifier("button_\(title)")
        let item = NSToolbarItem(itemIdentifier: identifier)
        item.label = title
        item.autovalidates = false
        item.isEnabled = true
        if kind == "items_system" {
            item.title = title
            item.isBordered = true
        } else {
            let button = NSButton(title: title, target: nil, action: nil)
            button.bezelStyle = .toolbar
            button.sizeToFit()
            item.view = button
        }
        made[identifier] = item
    }
    func named(_ title: String) -> NSToolbarItem.Identifier { NSToolbarItem.Identifier("button_\(title)") }
    let order: [NSToolbarItem.Identifier] = [
        named(titles[0]), named(titles[1]), NSToolbarItem.Identifier("NSToolbarSeparatorItem"), named(titles[2]),
        .flexibleSpace, named(titles[3]),
    ]
    let delegate = Items(order: order, made: made)
    run.kept.append(delegate)
    let toolbar = NSToolbar(identifier: "NativeThemeAppKitHost-\(styleName)-\(kind)")
    toolbar.delegate = delegate
    toolbar.displayMode = .iconOnly
    toolbar.allowsUserCustomization = false
    toolbar.autosavesConfiguration = false
    let window = NSWindow(
        contentRect: CGRect(x: 30, y: 200, width: 760, height: 120),
        styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
    window.isReleasedWhenClosed = false
    window.title = ""
    window.titleVisibility = .hidden
    window.toolbarStyle = style
    window.toolbar = toolbar
    defer { window.orderOut(nil) }
    makeKey(window, run)
    window.makeFirstResponder(nil)
    pump(0.5)
    guard let frameView = window.contentView?.superview else { throw Failure("the window has no frame view") }
    let t = run.table.sub(styleName).sub(kind)
    t["items"] = .list(toolbar.items.map { .text($0.itemIdentifier.rawValue) })
    t["visible_items"] = .list((toolbar.visibleItems ?? []).map { .text($0.itemIdentifier.rawValue) })
    t["asked"] = .list(delegate.asked.map { .text($0) })
    t["window_frame_pt_xywh"] = rectValue(window.frame)
    let barBottom = window.frame.height - window.contentLayoutRect.maxY
    t["title_and_tool_bar_height_pt"] = num(barBottom)
    t["title_bar_separator_style"] = .integer(Int(window.titlebarSeparatorStyle.rawValue))
    let views = viewsBelow(frameView, in: window).filter { $0.frame.minY < barBottom && $0.frame.height < 120 }
    t["views"] = .list(
        views.prefix(120).map { entry -> Value in
            let u = Table()
            u["depth"] = .integer(entry.depth)
            u["class"] = .text(String(describing: type(of: entry.view)))
            u["frame_pt_xywh"] = rectValue(entry.frame)
            if let button = entry.view as? NSButton { u["title"] = .text(button.title) }
            if let field = entry.view as? NSTextField { u["text"] = .text(field.stringValue) }
            return .table(u)
        })
    let zoom = window.standardWindowButton(.zoomButton)
    if let zoom { t["standard_buttons_end_pt"] = num(zoom.convert(zoom.bounds, to: nil).maxX) }
    var frames: [CGRect] = []
    for title in titles {
        guard let entry = views.first(where: { ($0.view as? NSButton)?.title == title }),
            let button = entry.view as? NSButton
        else {
            t.sub("buttons")[title] = .unavailable("no NSButton of this title among the window's views")
            if kind == "items_view" { run.fail("\(styleName) \(kind): no button \(title) among the window's views") }
            continue
        }
        frames.append(entry.frame)
        let u = t.sub("buttons").sub(title)
        u["frame_pt_xywh"] = rectValue(entry.frame)
        u["bezel_style"] = .integer(Int(button.bezelStyle.rawValue))
        u["alignment_insets_pt_tlbr"] = insetsValue(button.alignmentRectInsets)
        u["font"] = fontValue(button.font)
        let text = TextLine(title, button.font ?? NSFont.systemFont(ofSize: 0))
        u["text_width_pt"] = .number(text.width)
        u["side_room_pt"] = .number((Double(entry.frame.width) - text.width) / 2)
    }
    if let first = frames.first, let last = frames.last, frames.count == titles.count {
        t["first_inset_pt"] = num(first.minX)
        t["last_inset_pt"] = num(window.frame.width - last.maxX)
        t["gap_first_to_second_pt"] = num(frames[1].minX - first.maxX)
        t["gap_over_the_separator_pt"] = num(frames[2].minX - frames[1].maxX)
    }
    for appearance in appearances {
        window.appearance = NSAppearance(named: appearance.name)
        window.displayIfNeeded()
        pump(0.5)
        let u = t.sub(appearance.key)
        u["is_key"] = .flag(window.isKeyWindow)
        let folder = "\(run.folder)/\(appearance.key)"
        try FileManager.default.createDirectory(atPath: folder, withIntermediateDirectories: true)
        let path = "\(folder)/\(styleName)-\(kind)"
        var shots: [Shot] = []
        run.attempt("\(styleName) \(kind) \(appearance.key) window") {
            try captureWindow(window.windowNumber, to: path + ".png")
            let rep = try bitmap(atPath: path + ".png")
            shots.append(
                Shot(source: "window_1x", layer: try Layer(rep: rep, scale: Double(rep.pixelsWide) / Double(window.frame.width))))
        }
        run.attempt("\(styleName) \(kind) \(appearance.key) render") {
            shots.append(
                Shot(source: "render_2x", layer: try drawOffscreen(frameView, frameView.bounds, scale: 2, to: path + "-render-2x.png")))
        }
        var rows = CGRect(x: 0, y: 1, width: window.frame.width, height: barBottom - 3)
        if let last = frames.last { rows = CGRect(x: 0, y: last.minY + 1, width: window.frame.width, height: last.height - 2) }
        for shot in shots {
            let layer = shot.layer
            let empty = layer.box(CGRect(x: window.frame.width * 0.65, y: rows.midY, width: 1, height: 1))
            let ground = layer.at(empty.x0, empty.y0)
            let s = u.sub(shot.source)
            s["ground"] = .text(ground.hex)
            s["columns"] = .list(
                layer.groups(layer.box(rows), over: ground, gap: 1).prefix(60).map { group -> Value in
                    .list([
                        .number(group.left), .number(group.top), .number(group.right), .number(group.bottom),
                        .text(group.strongest.hex),
                    ])
                })
        }
    }
}
