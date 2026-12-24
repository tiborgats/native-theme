// The iOS host's more set (`set=more`, run.sh's IOS_HOST_SET; the 0.8.5
// probe passes, scratch-keep platform-measure/ios/probe-passes.md section 3),
// the launch settings `rtl` and `tint=<hex>` (its P-13 and P-14), and the
// event log the measure mode's driven scenes read (tools/ios-host/IosHost/
// MeasurePasses.swift).

import SwiftUI
import UIKit

/// The app: every event is logged (EventLog) before UIKit dispatches it.
/// Info.plist's NSPrincipalClass names it.
final class IosHostApplication: UIApplication {
    override func sendEvent(_ event: UIEvent) {
        EventLog.shared.record(event)
        super.sendEvent(event)
    }
}

/// The touches and key presses the app received while `recording`, stamped
/// with UIEvent's timestamp (seconds since the system started, the clock of
/// ProcessInfo.systemUptime).
@MainActor
final class EventLog {
    static let shared = EventLog()

    struct Entry {
        let time: Double
        let kind: String
        let phase: String
        let point: CGPoint?
        let window: String
        let detail: String

        var toml: String {
            "{ t = \(precise(time)), kind = \(quoted(kind)), phase = \(quoted(phase)), "
                + "point_pt = \(point.map { "[\(number($0.x)), \(number($0.y))]" } ?? absent), "
                + "window = \(quoted(window)), detail = \(quoted(detail)) }"
        }
    }

    var recording = false
    var entries: [Entry] = []
    /// The touches down after the last touch event.
    private(set) var touchesDown = 0
    private(set) var lastEventTime = 0.0
    /// Called with each entry as it is logged.
    var observer: ((Entry) -> Void)?

    func record(_ event: UIEvent) {
        guard recording else { return }
        var logged: [Entry] = []
        if event.type == .hover, let touches = event.allTouches {
            for touch in touches {
                let phase: String
                switch touch.phase {
                case .regionEntered: phase = "region_entered"
                case .regionMoved: phase = "region_moved"
                case .regionExited: phase = "region_exited"
                default: phase = "other \(touch.phase.rawValue)"
                }
                let window = touch.window.map { String(describing: type(of: $0)) } ?? "none"
                logged.append(
                    Entry(
                        time: touch.timestamp, kind: "hover", phase: phase, point: touch.location(in: nil),
                        window: window, detail: "pointer"))
            }
        } else if event.type == .touches, let touches = event.allTouches {
            for touch in touches where touch.phase != .stationary {
                let phase: String
                switch touch.phase {
                case .began: phase = "began"
                case .moved: phase = "moved"
                case .ended: phase = "ended"
                case .cancelled: phase = "cancelled"
                default: phase = "other \(touch.phase.rawValue)"
                }
                let window = touch.window.map { String(describing: type(of: $0)) } ?? "none"
                logged.append(
                    Entry(
                        time: touch.timestamp, kind: "touch", phase: phase, point: touch.location(in: nil),
                        window: window, detail: "tap_count \(touch.tapCount)"))
            }
            touchesDown = touches.filter { $0.phase != .ended && $0.phase != .cancelled }.count
        } else if let presses = event as? UIPressesEvent {
            for press in presses.allPresses where press.phase != .stationary {
                let phase: String
                switch press.phase {
                case .began: phase = "began"
                case .changed: phase = "changed"
                case .ended: phase = "ended"
                case .cancelled: phase = "cancelled"
                default: phase = "other \(press.phase.rawValue)"
                }
                let key = press.key.map { "key_code \($0.keyCode.rawValue) characters \($0.charactersIgnoringModifiers)" }
                logged.append(
                    Entry(
                        time: press.timestamp, kind: "press", phase: phase, point: nil, window: "none",
                        detail: key ?? "press_type \(press.type.rawValue)"))
            }
        } else {
            return
        }
        guard !logged.isEmpty else { return }
        lastEventTime = event.timestamp
        entries += logged
        for entry in logged { observer?(entry) }
    }

    /// An app event (a control's action, a recognizer firing), logged as a
    /// touch is, at ProcessInfo.systemUptime.
    func note(_ kind: String, _ detail: String) {
        guard recording else { return }
        let entry = Entry(
            time: ProcessInfo.processInfo.systemUptime, kind: kind, phase: "event", point: nil, window: "none",
            detail: detail)
        lastEventTime = entry.time
        entries.append(entry)
        observer?(entry)
    }
}

/// The launch settings run.sh passes for IOS_HOST_SETTINGS: `rtl` (beside
/// `-AppleLanguages (he) -AppleLocale he_IL`, which the system reads) and
/// `tint=<hex>` (six hex digits, a leading `#` allowed), the window's
/// tintColor.
struct LaunchSettings {
    let rtl: Bool
    let tintText: String?
    let tint: UIColor?

    static let current: LaunchSettings = {
        let arguments = Array(CommandLine.arguments.dropFirst())
        let text = arguments.first { $0.hasPrefix("tint=") }.map { String($0.dropFirst("tint=".count)) }
        var color: UIColor?
        if let text {
            let digits = text.hasPrefix("#") ? String(text.dropFirst()) : text
            if digits.count == 6, digits.allSatisfy({ $0.isHexDigit }), let value = UInt32(digits, radix: 16) {
                color = UIColor(
                    red: CGFloat((value >> 16) & 0xff) / 255, green: CGFloat((value >> 8) & 0xff) / 255,
                    blue: CGFloat(value & 0xff) / 255, alpha: 1)
            }
        }
        return LaunchSettings(rtl: arguments.contains("rtl"), tintText: text, tint: color)
    }()

    /// The settings and what UIKit made of them, as TOML lines of [screen].
    @MainActor
    func lines(_ view: UIView) -> [String] {
        func direction(_ value: UIUserInterfaceLayoutDirection) -> String {
            quoted(value == .rightToLeft ? "right_to_left" : "left_to_right")
        }
        return [
            "setting_rtl = \(rtl)",
            "setting_tint = \(tintText.map(quoted) ?? absent)",
            "layout_direction = \(direction(UIApplication.shared.userInterfaceLayoutDirection))",
            "effective_layout_direction = \(direction(view.effectiveUserInterfaceLayoutDirection))",
            "preferred_languages = [\(Locale.preferredLanguages.map(quoted).joined(separator: ", "))]",
            "locale = \(quoted(Locale.current.identifier))",
            "bundle_preferred_localizations = [\(Bundle.main.preferredLocalizations.map(quoted).joined(separator: ", "))]",
            "window_tint = \(colorValue(view.window?.tintColor, view.traitCollection))",
        ]
    }

    /// Why the run does not have the settings it was given (each a failure).
    @MainActor
    func problems(_ view: UIView) -> [String] {
        var problems: [String] = []
        if rtl
            && (UIApplication.shared.userInterfaceLayoutDirection != .rightToLeft
                || view.effectiveUserInterfaceLayoutDirection != .rightToLeft)
        {
            problems.append(
                "rtl: the layout direction is not right to left (languages \(Locale.preferredLanguages), "
                    + "localizations \(Bundle.main.preferredLocalizations))")
        }
        if let tintText, tint == nil { problems.append("tint=\(tintText): not six hex digits") }
        return problems
    }
}

/// Which part of a specimen the press mode presses (pressedStates' order).
final class PressPart {
    var index = 0
}

func partIndex(_ state: ButtonState) -> Int? {
    switch state {
    case .pressed, .pressedFirst: return 0
    case .pressedSecond: return 1
    case .pressedThird: return 2
    case .pressedFourth: return 3
    default: return nil
    }
}

/// A bar's item controls, left to right (a control inside another left out).
@MainActor
func barControls(_ bar: UIView) -> [UIView] {
    var controls: [UIView] = []
    func collect(_ view: UIView) {
        if view is UIControl {
            controls.append(view)
            return
        }
        view.subviews.forEach(collect)
    }
    bar.subviews.forEach(collect)
    return controls.sorted { $0.convert($0.bounds, to: bar).minX < $1.convert($1.bounds, to: bar).minX }
}

/// The page code's window's root: the status bar stays hidden, as under the
/// measure controller, where the code window is the topmost one.
final class CodeController: UIViewController {
    override var prefersStatusBarHidden: Bool { true }
}

/// A back button that keeps no menu: UIKit's history menu, opened by a held
/// press, would cover the press mode's next marker.
final class MenulessBarButtonItem: UIBarButtonItem {
    override var menu: UIMenu? {
        get { nil }
        set {}
    }
}

/// A view laid over a part of `owner` that takes no touch, for the press
/// mode's marker (armNext) to cover that part.
@MainActor
func partMarker(in owner: UIView) -> UIView {
    let marker = UIView()
    marker.backgroundColor = .clear
    marker.isUserInteractionEnabled = false
    owner.addSubview(marker)
    return marker
}

/// The text view's link: its press is no navigation and opens no menu.
final class LinkDelegate: NSObject, UITextViewDelegate {
    func textView(_ textView: UITextView, primaryActionFor textItem: UITextItem, defaultAction: UIAction) -> UIAction? {
        nil
    }

    func textView(
        _ textView: UITextView, menuConfigurationFor textItem: UITextItem, defaultMenu: UIMenu
    ) -> UITextItem.MenuConfiguration? {
        nil
    }
}

/// A plain table of titled sections.
final class SectionedRows: NSObject, UITableViewDataSource {
    let sections: [(title: String, rows: [String])]

    init(sections: [(title: String, rows: [String])]) { self.sections = sections }

    func numberOfSections(in tableView: UITableView) -> Int { sections.count }

    func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        sections.indices.contains(section) ? sections[section].rows.count : 0
    }

    func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        sections.indices.contains(section) ? sections[section].title : nil
    }

    func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "row", for: indexPath)
        var content = cell.defaultContentConfiguration()
        if sections.indices.contains(indexPath.section), sections[indexPath.section].rows.indices.contains(indexPath.row) {
            content.text = sections[indexPath.section].rows[indexPath.row]
        }
        cell.contentConfiguration = content
        return cell
    }
}

/// SwiftUI's group box on iOS.
struct GroupBoxSpecimen: View {
    var body: some View {
        GroupBox("Label") {
            Text("Content")
        }
    }
}

/// The more set's inline date picker's date, 2026-06-15 at noon in the
/// Gregorian calendar and the system's time zone.
let inlineDate: Date? = {
    var components = DateComponents()
    components.year = 2026
    components.month = 6
    components.day = 15
    components.hour = 12
    return Calendar(identifier: .gregorian).date(from: components)
}()

/// The more set's inset-grouped list of two sections (headers and footers,
/// a row with an image, one with a disclosure indicator, one with a
/// checkmark, a subtitle cell).
@MainActor
func twoSectionList() -> ListView {
    var configuration = UICollectionLayoutListConfiguration(appearance: .insetGrouped)
    configuration.backgroundColor = .clear
    configuration.headerMode = .supplementary
    configuration.footerMode = .supplementary
    let list = ListView(
        frame: CGRect(x: 0, y: 0, width: 300, height: 520),
        collectionViewLayout: UICollectionViewCompositionalLayout.list(using: configuration))
    list.isScrollEnabled = false
    list.backgroundColor = .clear
    let registration = UICollectionView.CellRegistration<UICollectionViewListCell, String> { cell, _, item in
        var content = item == "Subtitle" ? UIListContentConfiguration.subtitleCell() : cell.defaultContentConfiguration()
        content.text = item
        cell.accessories = []
        switch item {
        case "Image": content.image = UIImage(systemName: "star")
        case "Disclosure": cell.accessories = [.disclosureIndicator()]
        case "Checkmark": cell.accessories = [.checkmark()]
        case "Subtitle": content.secondaryText = "Secondary"
        default: break
        }
        cell.contentConfiguration = content
    }
    let header = UICollectionView.SupplementaryRegistration<UICollectionViewListCell>(
        elementKind: UICollectionView.elementKindSectionHeader
    ) { view, _, indexPath in
        var content = view.defaultContentConfiguration()
        content.text = "Header \(indexPath.section + 1)"
        view.contentConfiguration = content
    }
    let footer = UICollectionView.SupplementaryRegistration<UICollectionViewListCell>(
        elementKind: UICollectionView.elementKindSectionFooter
    ) { view, _, indexPath in
        var content = view.defaultContentConfiguration()
        content.text = "Footer \(indexPath.section + 1)"
        view.contentConfiguration = content
    }
    let source = UICollectionViewDiffableDataSource<Int, String>(collectionView: list) { view, indexPath, item in
        view.dequeueConfiguredReusableCell(using: registration, for: indexPath, item: item)
    }
    source.supplementaryViewProvider = { view, kind, indexPath in
        kind == UICollectionView.elementKindSectionHeader
            ? view.dequeueConfiguredReusableSupplementary(using: header, for: indexPath)
            : view.dequeueConfiguredReusableSupplementary(using: footer, for: indexPath)
    }
    var snapshot = NSDiffableDataSourceSnapshot<Int, String>()
    snapshot.appendSections([0, 1])
    snapshot.appendItems(["Image", "Disclosure", "Checkmark"], toSection: 0)
    snapshot.appendItems(["Subtitle", "Row", "Another row"], toSection: 1)
    source.apply(snapshot, animatingDifferences: false)
    list.source = source
    return list
}

/// Sets the text view's `borderStyle` (UITextView, iOS 17) where the SDK's
/// class has it; whether it did.
@MainActor
func setBorderStyle(_ textView: UITextView, _ value: Int) -> Bool {
    guard textView.responds(to: NSSelectorFromString("setBorderStyle:")) else { return false }
    textView.setValue(value, forKey: "borderStyle")
    return true
}

@MainActor
func borderStyleRead(_ textView: UITextView) -> String {
    guard textView.responds(to: NSSelectorFromString("borderStyle")),
        let value = textView.value(forKey: "borderStyle") as? Int
    else { return absent }
    return "\(value)"
}

/// The more set (`set=more`): the controls the 0.8.5 probe passes add, each
/// at rest, in the states it lists, light and dark over the solve backdrops,
/// pressed (where it lists a pressed state) by the press mode and hovered by
/// the hover mode, focused by the focus mode. A first responder takes no
/// software keyboard (an empty `inputView`), which would cover the page.
@MainActor
func moreSpecimens() -> [Specimen] {
    var list: [Specimen] = []
    list.append(
        Specimen(
            name: "text_field_focused", kind: "text_field", style: "rounded_rect", variant: [("moves", "caret")],
            sizes: [noSize], states: [.normal, .disabled, .firstResponder],
            make: { _ in
                let field = UITextField()
                field.borderStyle = .roundedRect
                field.text = "Text"
                field.inputView = UIView()
                return Sample(
                    view: field, control: field, spansWidth: true,
                    applyState: { state in
                        switch state {
                        case .normal, .focused, .hovered: return true
                        case .disabled: field.isEnabled = false
                        case .firstResponder: return field.becomeFirstResponder()
                        default: return false
                        }
                        return true
                    },
                    reads: { _ in
                        "is_first_responder = \(field.isFirstResponder)\nborder_style = \(field.borderStyle.rawValue)\n"
                    })
            }))
    list.append(
        Specimen(
            name: "text_field_clear", kind: "text_field", style: "rounded_rect", variant: [("clear_button_mode", "always")],
            sizes: [noSize], states: [.normal],
            make: { _ in
                let field = UITextField()
                field.borderStyle = .roundedRect
                field.text = "Text"
                field.clearButtonMode = .always
                return Sample(
                    view: field, control: field, spansWidth: true,
                    applyState: { state in state == .normal || state == .focused || state == .hovered },
                    reads: { _ in
                        let rect = field.clearButtonRect(forBounds: field.bounds)
                        return "clear_button_rect_pt = \(rectangle(rect))\nclear_button_mode = \(field.clearButtonMode.rawValue)\n"
                    })
            }))
    list.append(
        Specimen(
            name: "text_view_link", kind: "text_view", style: "read_only", variant: [("link", "one")], sizes: [noSize],
            states: [.normal, .pressed],
            make: { _ in
                let textView = UITextView()
                textView.isEditable = false
                textView.isScrollEnabled = false
                textView.backgroundColor = .clear
                let text = NSMutableAttributedString(
                    string: "Read the link here",
                    attributes: [.font: UIFont.preferredFont(forTextStyle: .body), .foregroundColor: UIColor.label])
                let range = NSRange(location: 9, length: 4)
                if let url = URL(string: "https://example.com") { text.addAttribute(.link, value: url, range: range) }
                textView.attributedText = text
                let delegate = LinkDelegate()
                textView.delegate = delegate
                let marker = partMarker(in: textView)
                // The press mode turns the text view's long presses off (the
                // loupe's and the link menu's, which a held press opens over
                // the page and which end the touch), listed in the read.
                var recognizers: [String]?
                func quietLongPresses() {
                    var listed: [String] = []
                    func visit(_ view: UIView) {
                        for recognizer in view.gestureRecognizers ?? [] where recognizer.name != "press" {
                            if recognizer is UILongPressGestureRecognizer { recognizer.isEnabled = false }
                            listed.append(
                                "{ class = \(quoted(String(describing: type(of: recognizer)))), "
                                    + "enabled = \(recognizer.isEnabled) }")
                        }
                        view.subviews.forEach(visit)
                    }
                    visit(textView)
                    recognizers = listed
                }
                return Sample(
                    view: textView, harnessSize: CGSize(width: 0, height: 44), spansWidth: true,
                    pressView: { textView },
                    pressTarget: {
                        quietLongPresses()
                        textView.layoutIfNeeded()
                        guard let start = textView.position(from: textView.beginningOfDocument, offset: range.location),
                            let end = textView.position(from: start, offset: range.length),
                            let textRange = textView.textRange(from: start, to: end)
                        else { return nil }
                        let rect = textView.firstRect(for: textRange)
                        guard !rect.isNull, !rect.isInfinite, !rect.isEmpty else { return nil }
                        marker.frame = rect
                        return marker
                    },
                    applyState: { state in [.normal, .pressed, .focused, .hovered].contains(state) },
                    reads: { _ in
                        let linkAttributes: [NSAttributedString.Key: Any] = textView.linkTextAttributes ?? [:]
                        let attributes = linkAttributes.sorted { $0.key.rawValue < $1.key.rawValue }.map {
                            "\(quoted($0.key.rawValue)) = \(plist($0.value))"
                        }
                        return "link_range = [\(range.location), \(range.length)]\n"
                            + "link_text_attributes = { \(attributes.joined(separator: ", ")) }\n"
                            + "recognizers = \(recognizers.map { "[\($0.joined(separator: ", "))]" } ?? absent)\n"
                    }, keep: [delegate])
            }))
    for (name, rounded) in [("text_view_area", false), ("text_view_area_rounded_rect", true)] {
        list.append(
            Specimen(
                name: name, kind: "text_view", style: "editable",
                variant: [("border_style", rounded ? "rounded_rect" : "default"), ("moves", "caret")], sizes: [noSize],
                states: [.normal, .firstResponder],
                make: { _ in
                    let textView = UITextView()
                    textView.text = "Text"
                    textView.font = .preferredFont(forTextStyle: .body)
                    textView.inputView = UIView()
                    let styled = rounded ? setBorderStyle(textView, 1) : true
                    return Sample(
                        view: textView, harnessSize: CGSize(width: 0, height: 80), spansWidth: true,
                        applyState: { state in
                            switch state {
                            case .normal, .focused, .hovered: return styled
                            case .firstResponder: return styled && textView.becomeFirstResponder()
                            default: return false
                            }
                        },
                        reads: { _ in
                            "is_first_responder = \(textView.isFirstResponder)\nborder_style = \(borderStyleRead(textView))\n"
                                + "border_style_set = \(styled)\n"
                        })
                }))
    }
    let progressStyles: [(String, UIProgressView.Style)] = [("progress_default", .default), ("progress_bar", .bar)]
    for (name, style) in progressStyles {
        list.append(
            Specimen(
                name: name, kind: "progress_view", style: name == "progress_bar" ? "bar" : "default", variant: [],
                sizes: [noSize], states: [.normal, .disabled],
                make: { _ in
                    let progress = UIProgressView(progressViewStyle: style)
                    progress.progress = 0.5
                    return Sample(
                        view: progress, spansWidth: true,
                        applyState: { state in
                            switch state {
                            case .normal, .focused, .hovered: return true
                            case .disabled: progress.tintAdjustmentMode = .dimmed
                            default: return false
                            }
                            return true
                        },
                        reads: { _ in
                            "progress = \(progress.progress)\ntint_adjustment_mode = \(progress.tintAdjustmentMode.rawValue)\n"
                        })
                }))
    }
    let spinnerStyles: [(String, UIActivityIndicatorView.Style)] = [("spinner_medium", .medium), ("spinner_large", .large)]
    for (name, style) in spinnerStyles {
        list.append(
            Specimen(
                name: name, kind: "activity_indicator", style: name == "spinner_large" ? "large" : "medium",
                variant: [("moves", "spinner")], sizes: [noSize], states: [.normal],
                make: { _ in
                    let spinner = UIActivityIndicatorView(style: style)
                    spinner.startAnimating()
                    return Sample(
                        view: spinner, applyState: { state in state == .normal || state == .focused || state == .hovered })
                }))
    }
    list.append(
        Specimen(
            name: "toolbar", kind: "toolbar", style: "default", variant: [], sizes: [noSize],
            states: [.normal, .pressedFirst, .pressedSecond, .pressedThird, .pressedFourth],
            make: { _ in
                let toolbar = UIToolbar(frame: CGRect(x: 0, y: 0, width: 300, height: 44))
                let edit = UIBarButtonItem(title: "Edit", style: .plain, target: nil, action: nil)
                let symbol = UIBarButtonItem(image: UIImage(systemName: "star"), style: .plain, target: nil, action: nil)
                let disabled = UIBarButtonItem(title: "Disabled", style: .plain, target: nil, action: nil)
                disabled.isEnabled = false
                let done = UIBarButtonItem(title: "Done", style: .done, target: nil, action: nil)
                toolbar.items = [edit, symbol, disabled, .flexibleSpace(), done]
                let part = PressPart()
                return Sample(
                    view: toolbar, spansWidth: true, pressView: { toolbar },
                    pressTarget: {
                        let controls = barControls(toolbar)
                        return controls.count == 4 ? controls[part.index] : nil
                    },
                    highlighted: {
                        let controls = barControls(toolbar)
                        return controls.count == 4 ? (controls[part.index] as? UIControl)?.isHighlighted : nil
                    },
                    applyState: { state in
                        if let index = partIndex(state) { part.index = index }
                        return state == .normal || state == .focused || state == .hovered || partIndex(state) != nil
                    },
                    reads: { _ in "item_controls = \(barControls(toolbar).count)\n" }, keep: [part])
            }))
    list.append(
        Specimen(
            name: "tab_bar_badge", kind: "tab_bar", style: "default", variant: [("badges", "3, 12")], sizes: [noSize],
            states: [.normal],
            make: { _ in
                let bar = UITabBar(frame: CGRect(x: 0, y: 0, width: 300, height: 49))
                let items = ["One", "Two", "Three"].enumerated().map { index, title in
                    UITabBarItem(title: title, image: UIImage(systemName: "star"), tag: index)
                }
                items[1].badgeValue = "3"
                items[2].badgeValue = "12"
                items[2].isEnabled = false
                bar.items = items
                bar.selectedItem = items.first
                return Sample(
                    view: bar, spansWidth: true,
                    applyState: { state in state == .normal || state == .focused || state == .hovered })
            }))
    list.append(
        Specimen(
            name: "nav_back", kind: "navigation_bar", style: "back", variant: [("back_title", "Back")], sizes: [noSize],
            states: [.normal, .pressed],
            make: { _ in
                let bar = UINavigationBar(frame: CGRect(x: 0, y: 0, width: 300, height: 44))
                let previous = UINavigationItem(title: "Back")
                previous.backBarButtonItem = MenulessBarButtonItem(
                    title: "Back", style: .plain, target: nil, action: nil)
                let top = UINavigationItem(title: "Title")
                bar.setItems([previous, top], animated: false)
                let back: @MainActor () -> UIView? = {
                    firstView(UIView.self, in: bar, where: { $0.accessibilityLabel == "Back" && $0 !== bar })
                        ?? barControls(bar).first
                }
                return Sample(
                    view: bar, spansWidth: true, pressView: { bar }, pressTarget: { back() },
                    highlighted: { (back() as? UIControl)?.isHighlighted },
                    reset: { bar.setItems([previous, top], animated: false) },
                    applyState: { state in [.normal, .pressed, .focused, .hovered].contains(state) },
                    reads: { _ in "top_item = \(bar.topItem?.title.map(quoted) ?? absent)\n" })
            }))
    list.append(
        Specimen(
            name: "inset_two_sections", kind: "list", style: "inset_grouped", variant: [("sections", "2")],
            sizes: [noSize], states: [.normal, .pressed], pageRows: 1,
            make: { _ in
                let view = twoSectionList()
                let first = IndexPath(item: 0, section: 0)
                return Sample(
                    view: view, harnessSize: CGSize(width: 0, height: 520), spansWidth: true, pressView: { view },
                    pressTarget: { view.cellForItem(at: first) },
                    highlighted: { view.cellForItem(at: first)?.isHighlighted },
                    reset: { deselectAll(view) },
                    applyState: { state in [.normal, .pressed, .focused, .hovered].contains(state) },
                    reads: { traits in cellReads(view.visibleCells, in: view, traits: traits) })
            }))
    list.append(
        Specimen(
            name: "plain_two_sections", kind: "table_view", style: "plain", variant: [("sections", "2")],
            sizes: [noSize], states: [.normal], pageRows: 2,
            make: { _ in
                let table = UITableView(frame: CGRect(x: 0, y: 0, width: 300, height: 300), style: .plain)
                let rows = SectionedRows(sections: [("Section 1", ["One", "Two"]), ("Section 2", ["Three", "Four"])])
                table.register(UITableViewCell.self, forCellReuseIdentifier: "row")
                table.dataSource = rows
                table.isScrollEnabled = false
                table.backgroundColor = .clear
                return Sample(
                    view: table, harnessSize: CGSize(width: 0, height: 300), spansWidth: true,
                    applyState: { state in state == .normal || state == .focused || state == .hovered },
                    reads: { traits in cellReads(table.visibleCells, in: table, traits: traits) }, keep: [rows])
            }))
    list.append(
        Specimen(
            name: "multiselect", kind: "list", style: "inset_grouped", variant: [("editing", "multiple_selection")],
            sizes: [noSize], states: [.normal], pageRows: 3,
            make: { _ in
                let items = ["One", "Two", "Three"]
                let view = listView(.insetGrouped, items: items) { cell, item in
                    var content = cell.defaultContentConfiguration()
                    content.text = item
                    cell.contentConfiguration = content
                    cell.accessories = [.multiselect(displayed: .whenEditing)]
                }
                fill(view, items, outline: false)
                view.allowsMultipleSelectionDuringEditing = true
                view.isEditing = true
                view.selectItem(at: IndexPath(item: 1, section: 0), animated: false, scrollPosition: [])
                return Sample(
                    view: view, harnessSize: CGSize(width: 0, height: 200), spansWidth: true,
                    applyState: { state in state == .normal || state == .focused || state == .hovered },
                    reads: { traits in
                        let selected = (view.indexPathsForSelectedItems ?? []).map { "\($0.item)" }.sorted()
                        return "selected_items = [\(selected.joined(separator: ", "))]\nis_editing = \(view.isEditing)\n"
                            + cellReads(view.visibleCells, in: view, traits: traits)
                    })
            }))
    list.append(
        Specimen(
            name: "date_inline", kind: "date_picker", style: "inline", variant: [("date", "2026-06-15")],
            sizes: [noSize], states: [.normal], pageRows: 1,
            make: { _ in
                let picker = UIDatePicker()
                picker.datePickerMode = .date
                picker.preferredDatePickerStyle = .inline
                if let inlineDate { picker.date = inlineDate }
                return Sample(
                    view: picker, harnessSize: CGSize(width: 0, height: 380), spansWidth: true,
                    applyState: { state in state == .normal || state == .focused || state == .hovered },
                    reads: { _ in
                        "date_set = \(inlineDate != nil)\ndate = \(quoted(String(describing: picker.date)))\n"
                            + "calendar = \(quoted(String(describing: picker.calendar.identifier)))\n"
                    })
            }))
    list.append(
        Specimen(
            name: "group_box", kind: "swiftui", style: "group_box", variant: [], sizes: [noSize], states: [.normal],
            make: { _ in
                let host = UIHostingController(rootView: GroupBoxSpecimen())
                host.view.backgroundColor = .clear
                let view: UIView = host.view
                return Sample(
                    view: view, harnessSize: CGSize(width: 0, height: 100), spansWidth: true,
                    applyState: { state in state == .normal || state == .focused || state == .hovered }, keep: [host])
            }))
    list.append(
        Specimen(
            name: "stepper", kind: "stepper", style: "default", variant: [], sizes: [noSize],
            states: [.normal, .pressedFirst, .pressedSecond, .disabled],
            make: { _ in
                let stepper = UIStepper()
                stepper.minimumValue = 0
                stepper.maximumValue = 10
                stepper.value = 5
                stepper.autorepeat = false
                let part = PressPart()
                let marker = partMarker(in: stepper)
                return Sample(
                    view: stepper, control: stepper, pressView: { stepper },
                    pressTarget: {
                        stepper.layoutIfNeeded()
                        let bounds = stepper.bounds
                        guard bounds.width > 0 else { return nil }
                        marker.frame = CGRect(
                            x: part.index == 0 ? 0 : bounds.midX, y: 0, width: bounds.width / 2, height: bounds.height)
                        return marker
                    },
                    highlighted: { stepper.isHighlighted || stepper.isTracking },
                    reset: { stepper.value = 5 },
                    applyState: { state in
                        if let index = partIndex(state) { part.index = index }
                        switch state {
                        case .normal, .focused, .hovered, .pressedFirst, .pressedSecond: return true
                        case .disabled: stepper.isEnabled = false
                        default: return false
                        }
                        return true
                    },
                    reads: { _ in "value = \(stepper.value)\n" }, keep: [part])
            }))
    return list
}
