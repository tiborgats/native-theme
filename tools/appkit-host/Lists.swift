// The cases of lists: the room under the last row, a row's icon, a sorted
// column's header and a source list's group row.

import AppKit

/// A table's rows, each cell made by `make` from its row and column.
@MainActor
final class Rows: NSObject, NSTableViewDataSource, NSTableViewDelegate {
    private let count: Int
    private let make: (Int, Int) -> NSView

    init(count: Int, make: @escaping (Int, Int) -> NSView) {
        self.count = count
        self.make = make
        super.init()
    }

    func numberOfRows(in tableView: NSTableView) -> Int { count }

    func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
        guard let tableColumn, let column = tableView.tableColumns.firstIndex(of: tableColumn) else { return nil }
        return make(row, column)
    }
}

final class Node: NSObject {
    let name: String
    let isGroup: Bool
    let children: [Node]
    let make: () -> NSView

    init(_ name: String, isGroup: Bool = false, children: [Node] = [], make: @escaping () -> NSView) {
        self.name = name
        self.isGroup = isGroup
        self.children = children
        self.make = make
        super.init()
    }
}

/// An outline view's nodes.
@MainActor
final class Outline: NSObject, NSOutlineViewDataSource, NSOutlineViewDelegate {
    private let roots: [Node]

    init(_ roots: [Node]) {
        self.roots = roots
        super.init()
    }

    private func children(_ item: Any?) -> [Node] { item == nil ? roots : (item as? Node)?.children ?? [] }

    func outlineView(_ outlineView: NSOutlineView, numberOfChildrenOfItem item: Any?) -> Int { children(item).count }
    func outlineView(_ outlineView: NSOutlineView, child index: Int, ofItem item: Any?) -> Any { children(item)[index] }
    func outlineView(_ outlineView: NSOutlineView, isItemExpandable item: Any) -> Bool { !children(item).isEmpty }
    func outlineView(_ outlineView: NSOutlineView, isGroupItem item: Any) -> Bool { (item as? Node)?.isGroup ?? false }
    func outlineView(_ outlineView: NSOutlineView, viewFor tableColumn: NSTableColumn?, item: Any) -> NSView? {
        (item as? Node)?.make()
    }
}

/// An `NSTableCellView` as Interface Builder's template makes it, its frames
/// those of Apple's sample TableViewPlayground (MainCell, 17 pt high: the
/// image 17 x 17 at 4, the text at 26) and its resizing by springs; the text
/// at 2 without an image.
@MainActor
func cellView(_ text: String, symbol: String?) -> NSTableCellView {
    let cell = NSTableCellView(frame: CGRect(x: 0, y: 0, width: 160, height: 17))
    let x: CGFloat = symbol == nil ? 2 : 26
    let field = NSTextField(labelWithString: text)
    field.lineBreakMode = .byTruncatingTail
    field.frame = CGRect(x: x, y: 0, width: 160 - x, height: 17)
    field.autoresizingMask = [.width]
    cell.addSubview(field)
    cell.textField = field
    if let symbol, let image = NSImage(systemSymbolName: symbol, accessibilityDescription: nil) {
        let view = NSImageView(image: image)
        view.imageScaling = .scaleProportionallyDown
        view.frame = CGRect(x: 4, y: 0, width: 17, height: 17)
        cell.addSubview(view)
        cell.imageView = view
    }
    return cell
}

@MainActor
func scrollView(_ table: NSTableView, _ size: CGSize) -> NSScrollView {
    let scroll = NSScrollView(frame: CGRect(origin: .zero, size: size))
    scroll.hasVerticalScroller = true
    scroll.documentView = table
    return scroll
}

@MainActor
func column(_ name: String, width: CGFloat) -> NSTableColumn {
    let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(name))
    column.width = width
    return column
}

@MainActor
func sourceList(_ stage: Stage, _ nodes: [Node], size: NSTableView.RowSizeStyle, width: CGFloat) -> NSOutlineView {
    let outline = NSOutlineView()
    let only = column("only", width: width)
    outline.addTableColumn(only)
    outline.outlineTableColumn = only
    outline.headerView = nil
    outline.style = .sourceList
    outline.rowSizeStyle = size
    let source = Outline(nodes)
    stage.run.kept.append(source)
    outline.dataSource = source
    outline.delegate = source
    outline.reloadData()
    outline.expandItem(nil, expandChildren: true)
    return outline
}

/// The cell view of `row`, a group row's too, which no column holds.
@MainActor
func cellOf(_ table: NSTableView, _ row: Int) -> NSTableCellView? {
    if let cell = table.view(atColumn: 0, row: row, makeIfNecessary: true) as? NSTableCellView { return cell }
    let rowView = table.rowView(atRow: row, makeIfNecessary: true)
    return rowView?.subviews.compactMap { $0 as? NSTableCellView }.first
}

/// The list's own metrics.
@MainActor
func listTable(_ table: NSTableView) -> Table {
    let t = Table()
    t["style"] = .integer(Int(table.style.rawValue))
    t["effective_style"] = .integer(Int(table.effectiveStyle.rawValue))
    t["row_size_style"] = .integer(Int(table.rowSizeStyle.rawValue))
    t["effective_row_size_style"] = .integer(Int(table.effectiveRowSizeStyle.rawValue))
    t["row_height_pt"] = num(table.rowHeight)
    t["intercell_spacing_pt_wh"] = sizeValue(table.intercellSpacing)
    return t
}

@MainActor
func listEnd(_ run: Run) throws {
    run.table["method"] = .text(
        "NSTableView of 30 rows (labels \"Row\"), no header, in an NSScrollView 180 x 150 pt with no border, per NSTableView.Style, and an NSOutlineView of the style sourceList; a second window whose content is an NSSplitViewController with the same source list as its sidebar item (full height) beside an empty view. at_top as shown, at_end after scrolling the clip view as far as constrainBoundsRect: lets it: visible the clip view's bounds in the table's points, room_above_first_row_pt the first row's top less the visible top, room_below_last_row_pt the visible bottom less the last row's bottom; the clip view's contentInsets; the table's frame. Pictures at the end: end.png, sidebar-end.png. "
            + stageMethod)
    let stage = Stage(run, width: 640, height: 380)
    var lists: [(name: String, table: NSTableView, scroll: NSScrollView)] = []
    let styles: [(String, NSTableView.Style)] = [
        ("automatic", .automatic), ("inset", .inset), ("plain", .plain), ("full_width", .fullWidth),
        ("source_list", .sourceList),
    ]
    for (index, entry) in styles.enumerated() {
        let table = NSTableView()
        table.style = entry.1
        table.headerView = nil
        table.addTableColumn(column("only", width: 150))
        let rows = Rows(count: 30) { _, _ in cellView("Row", symbol: nil) }
        stage.run.kept.append(rows)
        table.dataSource = rows
        table.delegate = rows
        let scroll = scrollView(table, CGSize(width: 180, height: 150))
        stage.add(scroll, 20 + CGFloat(index % 3) * 205, 20 + CGFloat(index / 3) * 175)
        table.reloadData()
        lists.append((entry.0, table, scroll))
    }
    func nodes() -> [Node] { (0..<30).map { _ in Node("Row") { cellView("Row", symbol: nil) } } }
    let outline = sourceList(stage, nodes(), size: .default, width: 150)
    let outlineScroll = scrollView(outline, CGSize(width: 180, height: 150))
    stage.add(outlineScroll, 430, 195)
    lists.append(("outline_source_list", outline, outlineScroll))
    stage.show()

    func ends(_ table: NSTableView, _ scroll: NSScrollView) -> Table {
        let t = listTable(table)
        let clip = scroll.contentView
        t["content_insets_pt_tlbr"] = insetsValue(clip.contentInsets)
        t["table_frame_pt_xywh"] = rectValue(table.frame)
        t["scroll_view_wh_pt"] = sizeValue(scroll.frame.size)
        let last = table.numberOfRows - 1
        func read(_ key: String) {
            let visible = table.convert(clip.bounds, from: clip)
            let u = t.sub(key)
            u["visible_pt_xywh"] = rectValue(visible)
            u["first_row_pt_xywh"] = rectValue(table.rect(ofRow: 0))
            u["last_row_pt_xywh"] = rectValue(table.rect(ofRow: last))
            u["room_above_first_row_pt"] = num(table.rect(ofRow: 0).minY - visible.minY)
            u["room_below_last_row_pt"] = num(visible.maxY - table.rect(ofRow: last).maxY)
        }
        func scrollTo(_ y: CGFloat) {
            let asked = CGRect(x: clip.bounds.minX, y: y, width: clip.bounds.width, height: clip.bounds.height)
            clip.scroll(to: clip.constrainBoundsRect(asked).origin)
            scroll.reflectScrolledClipView(clip)
            pump(0.2)
        }
        scrollTo(-10_000)
        read("at_top")
        scrollTo(10_000)
        read("at_end")
        return t
    }
    let reads = run.table.sub("lists")
    for (name, table, scroll) in lists { reads[name] = .table(ends(table, scroll)) }
    stage.eachAppearance { appearance, t in _ = stage.shoot(appearance, "end", t, solve: false) }

    let sidebarList = sourceList(stage, nodes(), size: .default, width: 180)
    let sidebarScroll = scrollView(sidebarList, CGSize(width: 220, height: 360))
    sidebarScroll.drawsBackground = false
    let side = NSViewController()
    side.view = sidebarScroll
    let main = NSViewController()
    main.view = NSView(frame: CGRect(x: 0, y: 0, width: 300, height: 360))
    let split = NSSplitViewController()
    let item = NSSplitViewItem(sidebarWithViewController: side)
    item.minimumThickness = 220
    split.addSplitViewItem(item)
    split.addSplitViewItem(NSSplitViewItem(viewController: main))
    let window = NSWindow(contentViewController: split)
    window.styleMask = [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView]
    window.title = ""
    window.isReleasedWhenClosed = false
    window.setContentSize(CGSize(width: 560, height: 360))
    window.setFrameOrigin(CGPoint(x: 60, y: 100))
    makeKey(window, run)
    pump(0.5)
    let t = ends(sidebarList, sidebarScroll)
    t["scroll_view_in_window_pt_xywh"] = rectValue(sidebarScroll.convert(sidebarScroll.bounds, to: nil))
    t["window_frame_pt_xywh"] = rectValue(window.frame)
    reads["split_view_sidebar"] = .table(t)
    for appearance in appearances {
        window.appearance = NSAppearance(named: appearance.name)
        pump(0.5)
        run.attempt("\(appearance.key) sidebar") {
            try captureWindow(window.windowNumber, to: stage.path(appearance.key, "sidebar-end"))
        }
    }
    window.orderOut(nil)
}

@MainActor
func rowIcon(_ run: Run) throws {
    run.table["method"] = .text(
        "lists 190 pt wide of three rows, each an NSTableCellView with its imageView and textField outlets set, as Interface Builder's template makes it (17 pt high, image 17 x 17 at 4, text at 26; given_*): row 0 the symbol square.fill, row 1 the same and selected, row 2 the symbol folder, text \"HHH\"; list_<size> an NSTableView of the style automatic, sidebar_<size> an NSOutlineView of the style sourceList, <size> its rowSizeStyle; what AppKit then gives as frames (image_frame, text_frame: in the cell, y up), font, image size, tint and text colour; the states rest (no list focused: an unemphasized selection) and focused_<list> (that list the first responder); per source of a row, over the commonest pixel of its cell's frame, the groups of ink, 3 pt apart: icon, title, gap_pt between their sides, gap_to_text_pt to the title's origin. "
            + stageMethod)
    let stage = Stage(run, width: 860, height: 330)
    let sizes: [(String, NSTableView.RowSizeStyle)] = [
        ("custom", .custom), ("default", .default), ("small", .small), ("medium", .medium), ("large", .large),
    ]
    let symbols = ["square.fill", "square.fill", "folder"]
    for symbol in symbols { _ = try symbolImage(symbol) }
    var lists: [(name: String, table: NSTableView)] = []
    for (index, entry) in sizes.enumerated() {
        let table = NSTableView()
        table.headerView = nil
        table.rowSizeStyle = entry.1
        table.addTableColumn(column("only", width: 150))
        let rows = Rows(count: symbols.count) { row, _ in cellView("HHH", symbol: symbols[row]) }
        stage.run.kept.append(rows)
        table.dataSource = rows
        table.delegate = rows
        table.reloadData()
        lists.append(("list_\(entry.0)", table))
        let outline = sourceList(
            stage, symbols.map { symbol in Node("Row") { cellView("HHH", symbol: symbol) } }, size: entry.1, width: 150)
        lists.append(("sidebar_\(entry.0)", outline))
        for (row, list) in [table, outline as NSTableView].enumerated() {
            list.selectRowIndexes(IndexSet(integer: 1), byExtendingSelection: false)
            stage.add(
                scrollView(list, CGSize(width: 155, height: 140)), 14 + CGFloat(index) * 168, 14 + CGFloat(row) * 155)
        }
    }
    stage.show()
    let line = TextLine("HHH", NSFont.systemFont(ofSize: NSFont.systemFontSize))
    run.table["given_image_frame_pt_xywh"] = nums([4, 0, 17, 17])
    run.table["given_text_x_pt"] = .number(26)
    let reads = run.table.sub("lists")
    for (name, table) in lists {
        let t = listTable(table)
        for row in 0..<symbols.count {
            let u = t.sub("row_\(row)")
            u["row_pt_xywh"] = rectValue(table.rect(ofRow: row))
            guard let cell = cellOf(table, row) else {
                run.fail("\(name) row \(row): no cell view")
                continue
            }
            u["cell_pt_xywh"] = rectValue(table.convert(cell.bounds, from: cell))
            if let image = cell.imageView {
                u["image_frame_pt_xywh"] = rectValue(image.frame)
                if let shown = image.image { u["image_size_pt_wh"] = sizeValue(shown.size) }
                u["image_tint_is_set"] = .flag(image.contentTintColor != nil)
            }
            if let text = cell.textField {
                u["text_frame_pt_xywh"] = rectValue(text.frame)
                u["text_font"] = fontValue(text.font)
            }
        }
        reads[name] = .table(t)
    }
    func read(_ appearance: String, _ state: String, _ t: Table, only: String?) {
        let shots = stage.shoot(appearance, state, t)
        for (name, table) in lists where only == nil || only == name {
            for row in 0..<symbols.count {
                guard let cell = cellOf(table, row) else { continue }
                let frame = stage.place(cell)
                let s = t.sub(name).sub("row_\(row)")
                s["text_color"] = colorValue(cell.textField?.textColor, appearance)
                s["background_style"] = .integer(Int(cell.backgroundStyle.rawValue))
                let font = cell.textField?.font
                let text = font.map { TextLine("HHH", $0) } ?? line
                for shot in shots {
                    let box = shot.layer.box(frame)
                    let ground = shot.layer.commonest(box).pixel
                    let u = s.sub(shot.source)
                    u["ground"] = .text(ground.hex)
                    let groups = shot.layer.groups(box, over: ground, gap: 3)
                    u["groups"] = .integer(groups.count)
                    guard groups.count >= 2 else { continue }
                    u["icon"] = .table(groups[0].table(from: frame.origin))
                    u["title"] = .table(groups[1].table(from: frame.origin))
                    u["gap_pt"] = .number(groups[1].left - groups[0].right)
                    u["gap_to_text_pt"] = .number(groups[1].left - text.before - groups[0].right)
                }
            }
        }
    }
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        stage.window.makeFirstResponder(nil)
        read(appearance, "rest", t.sub("rest"), only: nil)
        for name in ["list_custom", "sidebar_default"] {
            guard let table = lists.first(where: { $0.name == name })?.table else { continue }
            if !stage.window.makeFirstResponder(table) { run.fail("\(appearance) \(name): refused the focus") }
            read(appearance, "focused_\(name)", t.sub("focused_\(name)"), only: name)
        }
        stage.window.makeFirstResponder(nil)
    }
}

@MainActor
func headerSort(_ run: Run) throws {
    run.table["method"] = .text(
        "two NSTableView (style automatic and plain) with a header of three columns 130 pt wide, \"HHH\", \"HHH\" and three full blocks, in scroll views; each column with a sortDescriptorPrototype; the states unsorted, ascending and descending (the table's sortDescriptors the first column's, or none; indicator_image_is_set whether AppKit then gave the column an indicator image), and by_image (no sortDescriptors, the image NSAscendingSortIndicator set on the first column, and it the highlightedTableColumn, as the Rust probe's table has it); the header cell's font and rectangles for the column's headerRect; per source and column the groups of ink, 3 pt apart, of the headerRect less 1 pt at its left, 3 at its right and 3 above and below over its commonest pixel: title and, in the first column, arrow, with the stroke a chevron of its area would have; title_inset_pt the title's origin from the column's left side, arrow_to_side_pt the arrow's right side from the column's. "
            + stageMethod)
    let stage = Stage(run, width: 880, height: 180)
    let titles = ["HHH", "HHH", String(repeating: block, count: 3)]
    var tables: [(name: String, table: NSTableView)] = []
    for (index, entry) in [("automatic", NSTableView.Style.automatic), ("plain", NSTableView.Style.plain)].enumerated() {
        let table = NSTableView()
        table.style = entry.1
        for (at, title) in titles.enumerated() {
            let made = column("column\(at)", width: 130)
            made.title = title
            made.sortDescriptorPrototype = NSSortDescriptor(key: "key\(at)", ascending: true)
            table.addTableColumn(made)
        }
        let rows = Rows(count: 3) { _, _ in cellView("HHH", symbol: nil) }
        stage.run.kept.append(rows)
        table.dataSource = rows
        table.delegate = rows
        stage.add(scrollView(table, CGSize(width: 415, height: 130)), 15 + CGFloat(index) * 430, 20)
        table.reloadData()
        tables.append((entry.0, table))
    }
    stage.show()
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        for state in ["unsorted", "ascending", "descending", "by_image"] {
            let u = t.sub(state)
            for (name, table) in tables {
                let first = table.tableColumns[0]
                let sorted = state == "ascending" || state == "descending"
                table.sortDescriptors = sorted ? [NSSortDescriptor(key: "key0", ascending: state == "ascending")] : []
                if state == "by_image" {
                    table.setIndicatorImage(NSImage(named: "NSAscendingSortIndicator"), in: first)
                    table.highlightedTableColumn = first
                }
                pump(0.1)
                let s = u.sub(name)
                s["indicator_image_is_set"] = .flag(table.indicatorImage(in: first) != nil)
                if let image = table.indicatorImage(in: first) { s["indicator_image_size_pt_wh"] = sizeValue(image.size) }
            }
            let shots = stage.shoot(appearance, state, u)
            for (name, table) in tables {
                guard let header = table.headerView else { continue }
                let s = u.sub(name)
                s["header_frame_pt_xywh"] = rectValue(stage.place(header))
                for (at, made) in table.tableColumns.enumerated() {
                    let inHeader = header.headerRect(ofColumn: at)
                    let frame = stage.place(inHeader, of: header)
                    let c = s.sub("column_\(at)")
                    c["header_rect_pt_xywh"] = rectValue(frame)
                    c["column_rect_pt_xywh"] = rectValue(stage.place(table.rect(ofColumn: at), of: table))
                    c["font"] = fontValue(made.headerCell.font)
                    c["title_rect_pt_xywh"] = rectValue(
                        stage.place(made.headerCell.titleRect(forBounds: inHeader), of: header))
                    c["sort_indicator_rect_pt_xywh"] = rectValue(
                        stage.place(made.headerCell.sortIndicatorRect(forBounds: inHeader), of: header))
                    c["text_color"] = colorValue(made.headerCell.textColor, appearance)
                    let line = TextLine(made.title, made.headerCell.font ?? NSFont.systemFont(ofSize: 11))
                    for shot in shots {
                        let box = shot.layer.box(
                            CGRect(x: frame.minX + 1, y: frame.minY + 3, width: frame.width - 4, height: frame.height - 6))
                        let ground = shot.layer.commonest(box).pixel
                        let v = c.sub(shot.source)
                        v["ground"] = .text(ground.hex)
                        let groups = shot.layer.groups(box, over: ground, gap: 3)
                        guard let title = groups.first else {
                            v["title"] = .unavailable("nothing differs from the ground")
                            continue
                        }
                        v["title"] = .table(title.table(from: frame.origin))
                        v["title_inset_pt"] = .number(title.left - line.before - Double(frame.minX))
                        if groups.count > 1, let arrow = groups.last {
                            let a = arrow.table(from: frame.origin)
                            if let stroke = arrow.chevronStroke { a["chevron_stroke_by_area_pt"] = .number(stroke) }
                            v["arrow"] = .table(a)
                            v["arrow_to_side_pt"] = .number(Double(frame.maxX) - arrow.right)
                        }
                    }
                }
            }
            for (_, table) in tables where state == "by_image" {
                table.setIndicatorImage(nil, in: table.tableColumns[0])
                table.highlightedTableColumn = nil
            }
        }
    }
}

@MainActor
func sourceGroup(_ run: Run) throws {
    run.table["method"] = .text(
        "NSOutlineView of the style sourceList (rowSizeStyle default), two group rows (outlineView:isGroupItem:) each over two items, all expanded; the group rows' cells hold a label \"HHH\" (letters) or three full blocks (blocks), with the font a label has (label_font) or the small system font in bold (small_bold); per row what AppKit gives after layout: the row's rectangle, the cell's, the label's frame, font and colour; per source the ink of the cell's frame over its commonest pixel, box from the outline view's left side and the row's top; title_inset_pt the text's origin from the outline view's left side. "
            + stageMethod)
    let stage = Stage(run, width: 860, height: 260)
    var outlines: [(name: String, outline: NSOutlineView, text: String)] = []
    let kinds: [(String, String, NSFont?)] = [
        ("letters_label_font", "HHH", nil),
        ("letters_small_bold", "HHH", NSFont.boldSystemFont(ofSize: NSFont.smallSystemFontSize)),
        ("blocks_label_font", String(repeating: block, count: 3), nil),
        ("blocks_small_bold", String(repeating: block, count: 3), NSFont.boldSystemFont(ofSize: NSFont.smallSystemFontSize)),
    ]
    for (index, kind) in kinds.enumerated() {
        func group() -> Node {
            let items = (0..<2).map { _ in Node("Item") { cellView("HHH", symbol: nil) } }
            return Node("Group", isGroup: true, children: items) {
                let cell = cellView(kind.1, symbol: nil)
                if let font = kind.2 { cell.textField?.font = font }
                return cell
            }
        }
        let outline = sourceList(stage, [group(), group()], size: .default, width: 170)
        stage.add(scrollView(outline, CGSize(width: 200, height: 220)), 15 + CGFloat(index) * 210, 20)
        outlines.append((kind.0, outline, kind.1))
    }
    stage.show()
    let reads = run.table.sub("lists")
    for (name, outline, _) in outlines {
        let t = listTable(outline)
        t["floats_group_rows"] = .flag(outline.floatsGroupRows)
        t["indentation_per_level_pt"] = num(outline.indentationPerLevel)
        for row in 0..<outline.numberOfRows {
            let u = t.sub("row_\(row)")
            u["is_group"] = .flag((outline.item(atRow: row) as? Node)?.isGroup ?? false)
            u["row_pt_xywh"] = rectValue(outline.rect(ofRow: row))
            guard let cell = cellOf(outline, row) else {
                u["cell_pt_xywh"] = .unavailable("no cell view in the row")
                continue
            }
            u["cell_pt_xywh"] = rectValue(outline.convert(cell.bounds, from: cell))
            if let text = cell.textField {
                u["text_frame_pt_xywh"] = rectValue(text.frame)
                u["text_font"] = fontValue(text.font)
            }
        }
        reads[name] = .table(t)
    }
    stage.eachAppearance { appearance, t in
        t["named_colors"] = .table(namedColors(appearance))
        let shots = stage.shoot(appearance, "rest", t)
        for (name, outline, text) in outlines {
            for row in 0..<outline.numberOfRows {
                guard let cell = cellOf(outline, row) else {
                    run.fail("\(appearance) \(name) row \(row): no cell view")
                    continue
                }
                let rowFrame = stage.place(outline.rect(ofRow: row), of: outline)
                let origin = CGPoint(x: stage.place(outline).minX, y: rowFrame.minY)
                let s = t.sub(name).sub("row_\(row)")
                s["text_color"] = colorValue(cell.textField?.textColor, appearance)
                let isGroup = (outline.item(atRow: row) as? Node)?.isGroup ?? false
                let line = TextLine(isGroup ? text : "HHH", cell.textField?.font ?? NSFont.systemFont(ofSize: 0))
                for shot in shots {
                    let box = shot.layer.box(stage.place(cell))
                    let ground = shot.layer.commonest(box).pixel
                    guard let ink = shot.layer.ink(box, over: ground) else {
                        s[shot.source] = .unavailable("nothing differs from the ground")
                        continue
                    }
                    let u = ink.table(from: origin)
                    u["ground"] = .text(ground.hex)
                    u["title_inset_pt"] = .number(ink.left - line.before - Double(origin.x))
                    s[shot.source] = .table(u)
                }
            }
        }
    }
}
