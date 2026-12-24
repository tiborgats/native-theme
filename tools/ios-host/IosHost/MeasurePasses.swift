// The measure mode's 0.8.5 passes (scratch-keep platform-measure/ios/
// probe-passes.md section 4, P-1 to P-12), beside Measure.swift's:
//
// - `menus`: a pull-down menu (a gray UIButton, `showsMenuAsPrimaryAction`)
//   and a context menu (UIContextMenuInteraction) of every element kind, open,
//   an item highlighted under a held drag, driven by keys (the iPad) and
//   dismissed by a tap on a button outside it; their views, pixels and
//   animations.
// - `fields`: a text field first responder (its edges' pixels), a text view's
//   spelling mark, marked text and selection, a clear button, and the keys
//   (the iPad).
// - `progress`: UIProgressView's styles and their animation; the activity
//   indicator's layers, animations and twelve draws over a period.
// - `scroll`: the scroll indicator at seven content ratios and three styles,
//   its fade, a drag on it, the rubber band and scroll chaining.
// - `modals`: alert placement for 1 to 6 message lines, alert button roles,
//   sheets, popovers with arrows, and their animations.
// - `motion`: the animations of a switch, a segmented control, a button's
//   touch, an outline section and the theme change.
// - `timing`: long presses, double taps, the pan threshold, the stepper's
//   repeat and a row's reveal, from the events' own timestamps.
// - `calendar`: the inline date picker's cells on device pixels.
// - `metrics`: how a label's, a button's and a segment's width follows its
//   text; the cascade lists; scaled font sizes.
// - `raster`: hairlines and fractional frames, every pixel solved.
// - `bars`: a toolbar, a tab bar with badges and a navigation bar's back item.
// - `split`: a double-column split view with a sidebar (the iPad), portrait,
//   landscape, inactive, hovered and driven by keys.
//
// A scene whose drive script is not nil is driven by the UI test
// (IosHostUITests/DriveTests.swift; run.sh runs these passes through it):
// the app posts the script as an accessibility element's label
// (`drive-<n>`), the UI test performs it, and the app takes the drive as done
// once its touches have ended and no input came for driveQuietSeconds (or,
// for a script starting `@hold <s>`, s seconds after its first touch), else
// after driveTimeoutSeconds (a failure where no input came at all). Every
// touch and key press is logged with UIEvent's timestamp (EventLog).
//
// Pixels: a read asks for points or boxes (in the window's points) of the
// screenshot (or, `source = "draw"`, of the windows drawn at the read); each
// is written as a [[sample]]; a point or box asked for over black and over
// white in scenes of the same name, part and appearance is solved as
// solve.swift solves a crop (a = 1 - (W - B) / 255, F = B / a), as a
// [[solved_sample]] (a point, or a box's darkest pixel over white) or a
// [[solved_box]] (every pixel). Each scene's reads are its [[scene_read]],
// `record` naming the pass's record (menu, field, progress, spinner, scroll,
// alert_placement, alert_roles, sheet, popover, modal_animation, motion,
// timing, calendar, raster, bar, split); `metrics` writes [[metrics]],
// [[metrics_cascade]] and [[metrics_scaled_font]].

import CoreText
import UIKit

let driveQuietSeconds = 6.0
let driveTimeoutSeconds = 120.0

/// A pixel or a box of pixels a read asks for, in the window's points.
struct PixelPoint {
    let record: String
    let name: String
    let backdrop: String
    let point: CGPoint
    /// nil for the one pixel holding `point`.
    let box: CGRect?
    /// "point", "darkest" (the box's darkest pixel over white, solved) or
    /// "all" (every pixel of the box solved).
    let mode: String
    var detail: String = ""
    /// "screenshot" or "draw" (the windows drawn at the read).
    var source: String = "screenshot"
}

/// The pixels taken for a PixelPoint: `width` x `height` from `origin`, RGBA.
struct PixelSample {
    let scene: String
    let part: String
    let appearance: String
    let point: PixelPoint
    let originX: Int
    let originY: Int
    let width: Int
    let height: Int
    let rgba: [UInt8]
}

func hexBytes(_ bytes: [UInt8], _ at: Int) -> String {
    guard at >= 0, at + 3 < bytes.count else { return "absent" }
    return "#" + (at..<at + 4).map { String(format: "%02x", Int(bytes[$0])) }.joined()
}

/// A colour's 8-bit hex in sRGB (quoted), resolved for `traits`.
func hexOf(_ color: UIColor?, _ traits: UITraitCollection) -> String {
    guard let color, let space = extendedSRGB,
        let converted = color.resolvedColor(with: traits).cgColor.converted(
            to: space, intent: .defaultIntent, options: nil),
        let components = converted.components, components.count == 4
    else { return absent }
    return quoted(
        "#" + components.map { String(format: "%02x", Int((min(max($0, 0), 1) * 255).rounded())) }.joined())
}

/// A timing function's control points 1 and 2.
func controlPoints(_ function: CAMediaTimingFunction?) -> String {
    guard let function else { return absent }
    var first: [Float] = [0, 0]
    var second: [Float] = [0, 0]
    function.getControlPoint(at: 1, values: &first)
    function.getControlPoint(at: 2, values: &second)
    let values = (first + second).map { precise(Double($0)) }
    return "[[\(values[0]), \(values[1])], [\(values[2]), \(values[3])]]"
}

/// The animations of a layer tree with their timing functions' control
/// points, as inline tables.
func animationControlPoints(_ layer: CALayer, path: String) -> [String] {
    var lines: [String] = []
    for key in layer.animationKeys() ?? [] {
        guard let animation = layer.animation(forKey: key) else { continue }
        var points = controlPoints(animation.timingFunction)
        if let group = animation as? CAAnimationGroup {
            let inner = (group.animations ?? []).map { controlPoints($0.timingFunction) }
            points = "[\(inner.joined(separator: ", "))]"
        }
        lines.append("{ layer = \(quoted(path)), key = \(quoted(key)), control_points = \(points) }")
    }
    for (index, sublayer) in (layer.sublayers ?? []).enumerated() {
        lines += animationControlPoints(sublayer, path: "\(path).\(index)")
    }
    return lines
}

/// A layer tree's animations as one TOML value: each animation, and the
/// control points of its timing function.
func motionValue(_ layer: CALayer) -> String {
    "{ animations = [\(layerAnimations(layer, path: "0").joined(separator: ", "))], "
        + "control_points = [\(animationControlPoints(layer, path: "0").joined(separator: ", "))] }"
}

/// Records UIKit events of the passes' controls into the event log.
@MainActor
final class EventNotes: NSObject, UICollectionViewDelegate {
    @objc func primaryAction(_ sender: UIControl) { EventLog.shared.note("primary_action", "") }
    @objc func valueChanged(_ sender: UIControl) {
        let value = (sender as? UIStepper).map { "value \($0.value)" }
            ?? (sender as? UISegmentedControl).map { "segment \($0.selectedSegmentIndex)" } ?? ""
        EventLog.shared.note("value_changed", value)
    }
    @objc func touchDown(_ sender: UIControl) { EventLog.shared.note("touch_down", "") }
    @objc func touchUp(_ sender: UIControl) { EventLog.shared.note("touch_up", "") }
    @objc func singleTap(_ recognizer: UITapGestureRecognizer) { EventLog.shared.note("tap_single", "") }
    @objc func doubleTap(_ recognizer: UITapGestureRecognizer) { EventLog.shared.note("tap_double", "") }
    @objc func hover(_ recognizer: UIHoverGestureRecognizer) {
        let point = recognizer.location(in: nil)
        EventLog.shared.note(
            "hover_recognizer", "state \(recognizer.state.rawValue) point \(number(point.x)) \(number(point.y))")
    }
    @objc func pan(_ recognizer: UIPanGestureRecognizer) {
        guard recognizer.state == .began else { return }
        let translation = recognizer.translation(in: recognizer.view)
        EventLog.shared.note("pan_began", "translation \(number(translation.x)) \(number(translation.y))")
    }

    func collectionView(_ collectionView: UICollectionView, didSelectItemAt indexPath: IndexPath) {
        EventLog.shared.note("did_select", "item \(indexPath.item)")
        collectionView.deselectItem(at: indexPath, animated: false)
    }
}

/// A table whose rows all read "Row <n>".
@MainActor
final class CountedRows: NSObject, UITableViewDataSource {
    let count: Int

    init(count: Int) { self.count = count }

    func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int { count }

    func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: "row", for: indexPath)
        var content = cell.defaultContentConfiguration()
        content.text = "Row \(indexPath.row)"
        cell.contentConfiguration = content
        return cell
    }
}

extension MeasureController: UIContextMenuInteractionDelegate {
    func contextMenuInteraction(
        _ interaction: UIContextMenuInteraction, configurationForMenuAtLocation location: CGPoint
    ) -> UIContextMenuConfiguration? {
        UIContextMenuConfiguration(identifier: nil, previewProvider: nil) { [weak self] _ in self?.sampleMenu() }
    }
}

extension MeasureController {
    var screenScale: CGFloat { view.window?.windowScene?.screen.scale ?? 1 }

    var isPad: Bool { view.traitCollection.userInterfaceIdiom == .pad }

    // MARK: pixels

    func pixel(_ record: String, _ name: String, _ backdrop: String, at point: CGPoint, detail: String = "",
               source: String = "screenshot") {
        pixelPoints.append(
            PixelPoint(
                record: record, name: name, backdrop: backdrop, point: point, box: nil, mode: "point", detail: detail,
                source: source))
    }

    func pixelBox(_ record: String, _ name: String, _ backdrop: String, _ box: CGRect, mode: String,
                  detail: String = "", source: String = "screenshot") {
        pixelPoints.append(
            PixelPoint(
                record: record, name: name, backdrop: backdrop, point: CGPoint(x: box.midX, y: box.midY), box: box,
                mode: mode, detail: detail, source: source))
    }

    /// The pixels of `points` in an RGBA image `width` pixels wide.
    func cut(
        _ points: [PixelPoint], _ bytes: [UInt8], width: Int, height: Int, scene: String, part: String,
        appearance: String
    ) -> [PixelSample] {
        let scale = screenScale
        var taken: [PixelSample] = []
        for point in points {
            let rect = point.box ?? CGRect(origin: point.point, size: .zero)
            let x0 = Int((rect.minX * scale).rounded(.down))
            let y0 = Int((rect.minY * scale).rounded(.down))
            let x1 = point.box == nil ? x0 + 1 : max(x0 + 1, Int((rect.maxX * scale).rounded(.up)))
            let y1 = point.box == nil ? y0 + 1 : max(y0 + 1, Int((rect.maxY * scale).rounded(.up)))
            let left = max(0, x0)
            let top = max(0, y0)
            let right = min(width, x1)
            let bottom = min(height, y1)
            var values: [UInt8] = []
            if right > left && bottom > top {
                for y in top..<bottom {
                    let start = (y * width + left) * 4
                    let end = (y * width + right) * 4
                    if start >= 0 && end <= bytes.count { values += bytes[start..<end] }
                }
            }
            let complete = right > left && bottom > top && values.count == (right - left) * (bottom - top) * 4
            taken.append(
                PixelSample(
                    scene: scene, part: part, appearance: appearance, point: point, originX: left, originY: top,
                    width: complete ? right - left : 0, height: complete ? bottom - top : 0,
                    rgba: complete ? values : []))
        }
        return taken
    }

    /// The screenshot's samples of the scene's points (Measure.swift's received).
    func takePixelSamples(_ bytes: [UInt8], width: Int, height: Int, scene: String, part: String, appearance: String) {
        pixelSamples += cut(
            pixelPoints.filter { $0.source == "screenshot" }, bytes, width: width, height: height, scene: scene,
            part: part, appearance: appearance)
    }

    /// The scene's windows drawn now, bottom first (the page code's left out),
    /// as RGBA at the screen's scale.
    func drawnScreen() -> (bytes: [UInt8], width: Int, height: Int)? {
        guard let windowScene = view.window?.windowScene else { return nil }
        let format = UIGraphicsImageRendererFormat()
        format.scale = screenScale
        format.opaque = true
        format.preferredRange = .standard
        let windows = windowScene.windows.filter { !$0.isHidden && $0 !== codeWindow }
            .sorted { $0.windowLevel.rawValue < $1.windowLevel.rawValue }
        let image = UIGraphicsImageRenderer(bounds: view.bounds, format: format).image { _ in
            for window in windows { _ = window.drawHierarchy(in: window.frame, afterScreenUpdates: false) }
        }
        guard let cgImage = image.cgImage, let bytes = samples(cgImage) else { return nil }
        return (bytes, cgImage.width, cgImage.height)
    }

    /// The drawn samples (`source = "draw"`) of the points asked for so far.
    func takeDrawnSamples(scene: String, part: String, appearance: String) {
        let points = pixelPoints.filter { $0.source == "draw" }
        pixelPoints.removeAll { $0.source == "draw" }
        guard !points.isEmpty else { return }
        guard let drawn = drawnScreen() else {
            failures.append("\(scene)/\(part): the windows did not draw")
            return
        }
        pixelSamples += cut(
            points, drawn.bytes, width: drawn.width, height: drawn.height, scene: scene, part: part,
            appearance: appearance)
    }

    /// One pixel over black and over white solved: its alpha (the channels'
    /// mean), the channels' alpha spread, the colour (or "transparent") and
    /// whether a channel is brighter over black than over white.
    func solvedPixel(_ black: [UInt8], _ blackAt: Int, _ white: [UInt8], _ whiteAt: Int) -> String {
        guard blackAt >= 0, whiteAt >= 0, blackAt + 3 < black.count, whiteAt + 3 < white.count else { return absent }
        var alphas: [Double] = []
        var inconsistent = false
        for channel in 0..<3 {
            let b = Double(black[blackAt + channel])
            let w = Double(white[whiteAt + channel])
            if w < b { inconsistent = true }
            alphas.append(min(1, max(0, 1 - (w - b) / 255)))
        }
        let alpha = alphas.reduce(0, +) / 3
        let spread = (alphas.max() ?? 0) - (alphas.min() ?? 0)
        var color = quoted("transparent")
        if alpha > 0 {
            color = quoted(
                "#" + (0..<3).map { String(format: "%02x", Int(min(255, Double(black[blackAt + $0]) / alpha).rounded())) }
                    .joined())
        }
        return "{ alpha = \(String(format: "%.4f", alpha)), alpha_spread = \(String(format: "%.4f", spread)), "
            + "solved = \(color), black = \(quoted(hexBytes(black, blackAt))), white = \(quoted(hexBytes(white, whiteAt))), "
            + "inconsistent = \(inconsistent) }"
    }

    /// The [[sample]] tables, and the pairs over black and white solved.
    func solvedEntries() -> [String] {
        var lines: [String] = []
        var groups: [String: [PixelSample]] = [:]
        var order: [String] = []
        for sample in pixelSamples {
            let point = sample.point
            var text = """
                [[sample]]
                record = \(quoted(point.record))
                scene = \(quoted(sample.scene))
                part = \(quoted(sample.part))
                appearance = \(quoted(sample.appearance))
                name = \(quoted(point.name))
                backdrop = \(quoted(point.backdrop))
                mode = \(quoted(point.mode))
                source = \(quoted(point.source))
                detail = \(quoted(point.detail))
                point_pt = [\(number(point.point.x)), \(number(point.point.y))]
                box_pt = \(point.box.map(rectangle) ?? absent)
                box_px = [\(sample.originX), \(sample.originY), \(sample.width), \(sample.height)]

                """
            if sample.width * sample.height == 0 {
                text += "rgba = \(absent)\n"
            } else if sample.width * sample.height <= 64 {
                let values = stride(from: 0, to: sample.rgba.count, by: 4).map { quoted(hexBytes(sample.rgba, $0)) }
                text += "rgba = [\(values.joined(separator: ", "))]\n"
            } else {
                text += "rgba = \(quoted("\(sample.width * sample.height) pixels, solved below"))\n"
            }
            lines.append(text)
            let key = [point.record, sample.scene, sample.part, sample.appearance, point.name, point.source]
                .joined(separator: "|")
            if groups[key] == nil { order.append(key) }
            groups[key, default: []].append(sample)
        }
        for key in order {
            guard let group = groups[key], let black = group.first(where: { $0.point.backdrop == "black" }),
                let white = group.first(where: { $0.point.backdrop == "white" })
            else { continue }
            let point = white.point
            let head = """
                record = \(quoted(point.record))
                scene = \(quoted(white.scene))
                part = \(quoted(white.part))
                appearance = \(quoted(white.appearance))
                name = \(quoted(point.name))
                mode = \(quoted(point.mode))
                source = \(quoted(point.source))
                detail = \(quoted(point.detail))
                point_pt = [\(number(point.point.x)), \(number(point.point.y))]

                """
            guard black.width == white.width, black.height == white.height, white.width * white.height > 0 else {
                lines.append("[[solved_sample]]\n" + head + "solved = \(quoted("the two captures differ in size or are empty"))\n")
                continue
            }
            switch point.mode {
            case "all":
                var pixels: [String] = []
                for row in 0..<white.height {
                    for column in 0..<white.width {
                        let at = (row * white.width + column) * 4
                        pixels.append(
                            "{ x_px = \(white.originX + column), y_px = \(white.originY + row), "
                                + "value = \(solvedPixel(black.rgba, at, white.rgba, at)) }")
                    }
                }
                lines.append(
                    "[[solved_box]]\n" + head
                        + "box_px = [\(white.originX), \(white.originY), \(white.width), \(white.height)]\n"
                        + "pixels = [\(pixels.joined(separator: ", "))]\n")
            case "darkest":
                var darkest = 0
                var lowest = Int.max
                for at in stride(from: 0, to: white.rgba.count - 3, by: 4) {
                    let sum = Int(white.rgba[at]) + Int(white.rgba[at + 1]) + Int(white.rgba[at + 2])
                    if sum < lowest {
                        lowest = sum
                        darkest = at
                    }
                }
                let index = darkest / 4
                lines.append(
                    "[[solved_sample]]\n" + head
                        + "pixel_px = [\(white.originX + index % white.width), \(white.originY + index / white.width)]\n"
                        + "solved = \(solvedPixel(black.rgba, darkest, white.rgba, darkest))\n")
            default:
                lines.append(
                    "[[solved_sample]]\n" + head + "pixel_px = [\(white.originX), \(white.originY)]\n"
                        + "solved = \(solvedPixel(black.rgba, 0, white.rgba, 0))\n")
            }
        }
        return lines
    }

    // MARK: driving

    /// Posts `script` for the UI test and calls `done` once the drive is over
    /// (the file's header); its events and how it ended go to notes["drive"].
    func runDrive(_ script: String, then done: @escaping () -> Void) {
        guard driven else {
            notes["drive"] = "{ script = \(quoted(script)), completed = \(quoted("not driven")) }"
            done()
            return
        }
        driveNumber += 1
        let number = driveNumber
        let serial = sceneSerial
        let log = EventLog.shared
        log.entries = []
        log.recording = true
        let hold = script.hasPrefix("@hold ")
            ? script.split(separator: ";").first.flatMap {
                Double($0.dropFirst("@hold ".count).trimmingCharacters(in: .whitespaces))
            } : nil
        let marker = UIView(frame: CGRect(x: 0, y: view.bounds.height - 2, width: 2, height: 2))
        marker.backgroundColor = .clear
        marker.isUserInteractionEnabled = false
        marker.isAccessibilityElement = true
        marker.accessibilityIdentifier = "drive-\(number)"
        marker.accessibilityLabel = script
        view.addSubview(marker)
        driveMarker = marker
        let posted = ProcessInfo.processInfo.systemUptime
        mark("drive \(number): \(script)")
        func check() {
            guard sceneSerial == serial else { return }
            let now = ProcessInfo.processInfo.systemUptime
            let began = log.entries.first { $0.kind == "touch" && $0.phase == "began" }
            var completed: String?
            if let hold {
                if let began, now - began.time >= hold { completed = "held" }
            } else if !log.entries.isEmpty && log.touchesDown == 0 && now - log.lastEventTime >= driveQuietSeconds {
                completed = "quiet"
            }
            if completed == nil && now - posted > driveTimeoutSeconds {
                completed = "timeout"
                if log.entries.isEmpty { failures.append("drive \(number) (\(script)): no input within \(driveTimeoutSeconds) s") }
            }
            guard let completed else {
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) { check() }
                return
            }
            marker.removeFromSuperview()
            notes["drive"] = "{ number = \(number), script = \(quoted(script)), completed = \(quoted(completed)), "
                + "posted_uptime_s = \(precise(posted)), done_uptime_s = \(precise(now)), "
                + "events = [\(log.entries.map { $0.toml }.joined(separator: ", "))] }"
            if hold == nil { log.recording = false }
            done()
        }
        check()
    }

    /// Calls `probe` every `interval` seconds for `seconds` (while the scene
    /// lasts), into notes[key]: `{ t, uptime_s, <probe> }` tables.
    func sampleEvery(_ interval: Double, for seconds: Double, key: String, _ probe: @escaping @MainActor () -> String) {
        let serial = sceneSerial
        let start = ProcessInfo.processInfo.systemUptime
        var samples: [String] = []
        func tick() {
            guard sceneSerial == serial else { return }
            let uptime = ProcessInfo.processInfo.systemUptime
            samples.append("{ t = \(precise(uptime - start)), uptime_s = \(precise(uptime)), \(probe()) }")
            notes[key] = "[\(samples.joined(separator: ", "))]"
            if uptime - start < seconds { DispatchQueue.main.asyncAfter(deadline: .now() + interval) { tick() } }
        }
        tick()
    }

    /// Calls `probe` at each of `times` seconds from now, into notes[key].
    func sampleAt(_ times: [Double], key: String, _ probe: @escaping @MainActor () -> String) {
        let serial = sceneSerial
        let start = ProcessInfo.processInfo.systemUptime
        var samples: [String] = []
        for time in times {
            DispatchQueue.main.asyncAfter(deadline: .now() + time) { [weak self] in
                guard let self, self.sceneSerial == serial else { return }
                let now = ProcessInfo.processInfo.systemUptime - start
                samples.append("{ t = \(precise(now)), \(probe()) }")
                self.notes[key] = "[\(samples.joined(separator: ", "))]"
            }
        }
    }

    func eventsValue() -> String { "[\(EventLog.shared.entries.map { $0.toml }.joined(separator: ", "))]" }

    /// A view's centre in the window, for a drive script.
    func centre(_ view: UIView?) -> (x: String, y: String)? {
        guard let view, view.window != nil else { return nil }
        let frame = view.convert(view.bounds, to: nil)
        return (number(frame.midX), number(frame.midY))
    }

    func frameValue(_ view: UIView?) -> String {
        guard let view else { return absent }
        return rectangle(view.convert(view.bounds, to: nil))
    }

    /// The view that is first responder in the windows, by class.
    func firstResponderName() -> String {
        guard let windowScene = view.window?.windowScene else { return absent }
        var found: UIView?
        func visit(_ shown: UIView) {
            guard found == nil else { return }
            if shown.isFirstResponder {
                found = shown
                return
            }
            shown.subviews.forEach(visit)
        }
        for window in windowScene.windows { visit(window) }
        return found.map { quoted(String(describing: type(of: $0))) } ?? absent
    }

    /// The whole view as a region over `fill` (a presentation or a menu
    /// spans it).
    func wholeRegion(_ name: String, _ fill: String) -> MeasureRegion {
        MeasureRegion(name: name, backdrop: fill, rect: { [weak self] in self?.view.bounds ?? .zero })
    }

    // MARK: P-1 menus

    @objc func findCommand(_ sender: Any?) { EventLog.shared.note("key_command", "Find") }

    /// Every element kind a UIMenu holds: plain, with an image, with a
    /// subtitle, destructive, disabled, on, mixed, an inline section, a
    /// submenu and a key command.
    func sampleMenu() -> UIMenu {
        func action(
            _ title: String, image: String? = nil, attributes: UIMenuElement.Attributes = [],
            state: UIMenuElement.State = .off
        ) -> UIAction {
            UIAction(title: title, image: image.flatMap { UIImage(systemName: $0) }, attributes: attributes, state: state) {
                _ in EventLog.shared.note("menu_action", title)
            }
        }
        let subtitled = action("Three")
        subtitled.subtitle = "Subtitle"
        let section = UIMenu(title: "Section", options: .displayInline, children: [action("Inline one"), action("Inline two")])
        let more = UIMenu(title: "More", children: [action("Sub one"), action("Sub two")])
        let find = UIKeyCommand(
            title: "Find", action: #selector(MeasureController.findCommand(_:)), input: "f", modifierFlags: .command)
        return UIMenu(children: [
            action("One"), action("Two", image: "star"), subtitled, action("Delete", attributes: .destructive),
            action("Disabled", attributes: .disabled), action("On", state: .on), action("Mixed", state: .mixed), section,
            more, find,
        ])
    }

    /// The open menus' views: those whose class names a context menu, in
    /// every window but the page code's, outermost first.
    func menuViews() -> [UIView] {
        guard let windowScene = view.window?.windowScene else { return [] }
        var found: [UIView] = []
        func visit(_ shown: UIView) {
            if String(describing: type(of: shown)).contains("ContextMenu") {
                found.append(shown)
                return
            }
            shown.subviews.forEach(visit)
        }
        for window in windowScene.windows where window !== codeWindow && !window.isHidden { visit(window) }
        return found
    }

    func menuLabels() -> [UILabel] {
        var labels: [UILabel] = []
        func visit(_ shown: UIView) {
            if let label = shown as? UILabel, !(label.text ?? "").isEmpty { labels.append(label) }
            shown.subviews.forEach(visit)
        }
        menuViews().forEach(visit)
        return labels
    }

    func menuLabel(_ text: String) -> UILabel? { menuLabels().first { $0.text == text } }

    func commonAncestor(_ first: UIView, _ second: UIView) -> UIView? {
        var chain: [UIView] = []
        var current: UIView? = first
        while let shown = current {
            chain.append(shown)
            current = shown.superview
        }
        current = second
        while let shown = current {
            if chain.contains(where: { $0 === shown }) { return shown }
            current = shown.superview
        }
        return nil
    }

    /// The menu's panel: the nearest view holding its first and its seventh
    /// item's labels.
    func menuPanel() -> UIView? {
        guard let one = menuLabel("One"), let mixed = menuLabel("Mixed") else { return nil }
        return commonAncestor(one, mixed)
    }

    /// The thick separator below `label` in `panel` (a view 4 to 12 points
    /// high and at least half the panel wide), in the window.
    func thickSeparator(in panel: UIView, below label: UIView) -> CGRect? {
        let bottom = label.convert(label.bounds, to: nil).maxY
        let width = panel.bounds.width
        var best: CGRect?
        func visit(_ shown: UIView) {
            let frame = shown.convert(shown.bounds, to: nil)
            if frame.height >= 4 && frame.height <= 12 && frame.width >= width / 2 && frame.minY >= bottom - 1
                && (best.map { frame.minY < $0.minY } ?? true)
            {
                best = frame
            }
            shown.subviews.forEach(visit)
        }
        visit(panel)
        return best
    }

    /// Each menu label's text and the backgrounds of it and its three
    /// nearest ancestors (the highlighted item's row changes one).
    func menuState() -> String {
        let labels = menuLabels().map { label -> String in
            var colors: [String] = []
            var current: UIView? = label
            for _ in 0..<4 {
                guard let shown = current else { break }
                colors.append(hexOf(shown.backgroundColor, shown.traitCollection))
                current = shown.superview
            }
            return "{ text = \(quoted(label.text ?? "")), frame_pt = \(frameValue(label)), backgrounds = [\(colors.joined(separator: ", "))] }"
        }
        return "menu_open = \(!menuViews().isEmpty), labels = [\(labels.joined(separator: ", "))]"
    }

    func windowsValue() -> String {
        guard let windowScene = view.window?.windowScene else { return absent }
        let windows = windowScene.windows.map { window -> String in
            "{ class = \(quoted(String(describing: type(of: window)))), hidden = \(window.isHidden), "
                + "level = \(number(window.windowLevel.rawValue)), key = \(window.isKeyWindow), "
                + "page_code = \(window === codeWindow), app = \(window === view.window) }"
        }
        return "[\(windows.joined(separator: ", "))]"
    }

    /// The menu scenes' stage over `fill`: the menu button at the top, the
    /// context menu's view in the middle, a button outside them at the bottom.
    func menuStage(fill: String) -> [MeasureRegion] {
        UIView.setAnimationsEnabled(true)
        let backdrop = cell(x: 0, y: 0, width: view.bounds.width, height: view.bounds.height, fill: fill)
        var configuration = UIButton.Configuration.gray()
        configuration.title = "Menu"
        let button = UIButton(configuration: configuration)
        button.menu = sampleMenu()
        button.showsMenuAsPrimaryAction = true
        backdrop.addSubview(button)
        button.sizeToFit()
        button.frame.origin = CGPoint(x: margin, y: stageTop + 40)
        let context = UILabel()
        context.text = "Context"
        context.font = .preferredFont(forTextStyle: .body)
        context.textAlignment = .center
        context.isUserInteractionEnabled = true
        context.addInteraction(UIContextMenuInteraction(delegate: self))
        backdrop.addSubview(context)
        context.frame = CGRect(x: view.bounds.midX - 80, y: view.bounds.height * 0.45, width: 160, height: 44)
        var outsideConfiguration = UIButton.Configuration.gray()
        outsideConfiguration.title = "Outside"
        let outside = UIButton(configuration: outsideConfiguration)
        outside.addAction(UIAction { _ in EventLog.shared.note("outside_button", "") }, for: .primaryActionTriggered)
        backdrop.addSubview(outside)
        outside.sizeToFit()
        outside.frame.origin = CGPoint(x: margin, y: view.bounds.height - view.safeAreaInsets.bottom - 120)
        named["menu_button"] = button
        named["context_view"] = context
        named["outside_button"] = outside
        return [
            MeasureRegion(name: "menu", backdrop: fill, rect: { [weak self] in
                guard let self else { return .zero }
                guard let panel = self.menuPanel() else { return self.view.bounds }
                return panel.convert(panel.bounds, to: nil).insetBy(dx: -24, dy: -24).intersection(self.view.bounds)
            })
        ]
    }

    func menuRead(_ read: SceneRead, kind: String, state: String, fill: String, appearance: String) {
        read.set("record", quoted("menu"))
        read.set("kind", quoted(kind))
        read.set("state", quoted(state))
        read.set("windows", windowsValue())
        read.set("menu_state", "{ \(menuState()) }")
        read.set("menu_button_frame_pt", frameValue(named["menu_button"]))
        read.set("context_view_frame_pt", frameValue(named["context_view"]))
        for (index, root) in menuViews().enumerated() {
            read.views += tree(root, label: "menu_\(index)", limit: 300, depth: 32)
        }
        guard let panel = menuPanel() else {
            read.set("panel", absent)
            return
        }
        let panelFrame = panel.convert(panel.bounds, to: nil)
        read.set("panel_class", quoted(String(describing: type(of: panel))))
        read.set("panel_frame_pt", rectangle(panelFrame))
        if let one = menuLabel("One") {
            let frame = one.convert(one.bounds, to: nil)
            pixel("menu", "top_row", fill, at: CGPoint(x: panelFrame.midX, y: frame.midY))
        }
        if let mixed = menuLabel("Mixed"), let gap = thickSeparator(in: panel, below: mixed) {
            read.set("group_gap_frame_pt", rectangle(gap))
            pixel("menu", "group_gap", fill, at: CGPoint(x: panelFrame.midX, y: gap.midY))
        } else {
            read.set("group_gap_frame_pt", absent)
        }
        if let two = menuLabel("Two") {
            let frame = two.convert(two.bounds, to: nil)
            pixel("menu", "item_two", fill, at: CGPoint(x: panelFrame.midX, y: frame.midY))
            if state == "open" && kind == "pull_down" { memory["menu_two_\(appearance)"] = CGPoint(x: frame.midX, y: frame.midY) }
        }
    }

    /// Dismisses the open menus, once no touch is down (at most 15 s), and
    /// turns the animations off again.
    func closeMenus(_ done: @escaping () -> Void) {
        let started = ProcessInfo.processInfo.systemUptime
        func attempt() {
            if EventLog.shared.touchesDown > 0 && ProcessInfo.processInfo.systemUptime - started < 15 {
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.2) { attempt() }
                return
            }
            EventLog.shared.recording = false
            EventLog.shared.observer = nil
            (named["menu_button"] as? UIButton)?.contextMenuInteraction?.dismissMenu()
            for interaction in named["context_view"]?.interactions ?? [] {
                (interaction as? UIContextMenuInteraction)?.dismissMenu()
            }
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) {
                UIView.setAnimationsEnabled(false)
                done()
            }
        }
        attempt()
    }

    func menuScenes() -> [MeasureScene] {
        var list: [MeasureScene] = []
        for appearance in appearances {
            for fill in ["black", "white"] {
                list.append(
                    MeasureScene(
                        name: "menu", part: "pull_down", backdrop: fill, appearance: appearance, settle: 1.5,
                        settles: true,
                        setup: { c in
                            let regions = c.menuStage(fill: fill)
                            // The menu's animations 0, 50, 100 and 200 ms after the tap's touch ended.
                            var seen = false
                            EventLog.shared.observer = { [weak c] entry in
                                guard let c, !seen, entry.kind == "touch", entry.phase == "ended" else { return }
                                seen = true
                                c.sampleAt([0, 0.05, 0.1, 0.2], key: "menu_animation") {
                                    "views = [\(c.menuViews().map { motionValue($0.layer) }.joined(separator: ", "))]"
                                }
                            }
                            return regions
                        },
                        read: { c, read in
                            c.menuRead(read, kind: "pull_down", state: "open", fill: fill, appearance: appearance.name)
                            read.set("animation", c.notes["menu_animation"] ?? absent)
                        },
                        teardown: { c, done in c.closeMenus(done) },
                        drive: { c in c.centre(c.named["menu_button"]).map { "tap \($0.x) \($0.y)" } }))
                list.append(
                    MeasureScene(
                        name: "menu", part: "context", backdrop: fill, appearance: appearance, settle: 1.5, settles: true,
                        setup: { c in c.menuStage(fill: fill) },
                        read: { c, read in c.menuRead(read, kind: "context", state: "open", fill: fill, appearance: appearance.name) },
                        teardown: { c, done in c.closeMenus(done) },
                        drive: { c in c.centre(c.named["context_view"]).map { "press \($0.x) \($0.y) 1.0" } }))
                list.append(
                    MeasureScene(
                        name: "menu", part: "highlighted", backdrop: fill, appearance: appearance, settle: 0.2,
                        settles: false,
                        setup: { c in
                            let regions = c.menuStage(fill: fill)
                            c.sampleEvery(0.25, for: 8, key: "menu_highlight") { c.menuState() }
                            return regions
                        },
                        read: { c, read in
                            c.menuRead(read, kind: "pull_down", state: "highlighted", fill: fill, appearance: appearance.name)
                            read.set("item_two_from", c.memory["menu_two_\(appearance.name)"].map {
                                "[\(number($0.x)), \(number($0.y))]"
                            } ?? absent)
                            read.set("highlight_samples", c.notes["menu_highlight"] ?? absent)
                        },
                        teardown: { c, done in c.closeMenus(done) },
                        drive: { c in
                            guard let from = c.centre(c.named["menu_button"]),
                                let to = c.memory["menu_two_\(appearance.name)"]
                            else { return nil }
                            return "@hold 3; drag \(from.x) \(from.y) \(number(to.x)) \(number(to.y)) 0.6 8"
                        }))
            }
        }
        if isPad {
            list.append(
                MeasureScene(
                    name: "menu", part: "keys", backdrop: "white", appearance: appearances[0], settle: 0.5, settles: true,
                    setup: { c in
                        let regions = c.menuStage(fill: "white")
                        c.sampleEvery(0.25, for: 40, key: "menu_keys") { c.menuState() }
                        return regions
                    },
                    read: { c, read in
                        read.set("record", quoted("menu"))
                        read.set("kind", quoted("pull_down"))
                        read.set("state", quoted("keys"))
                        read.set("key_samples", c.notes["menu_keys"] ?? absent)
                        read.set("events", c.eventsValue())
                    },
                    teardown: { c, done in c.closeMenus(done) },
                    drive: { c in
                        c.centre(c.named["menu_button"]).map {
                            "tap \($0.x) \($0.y); sleep 1.5; key down; sleep 0.7; key down; sleep 0.7; key return; "
                                + "sleep 1.5; tap \($0.x) \($0.y); sleep 1.5; key escape"
                        }
                    }))
        } else {
            reads.append("[[menu_keys]]\nstate = \(absent)\nreason = \"the iPad's (a hardware keyboard), not the phone's\"\n")
        }
        list.append(
            MeasureScene(
                name: "menu", part: "dismissal", backdrop: "white", appearance: appearances[0], settle: 0.5, settles: true,
                setup: { c in
                    let regions = c.menuStage(fill: "white")
                    c.sampleEvery(0.05, for: 30, key: "menu_dismissal") {
                        let windows = c.view.window?.windowScene?.windows.filter { $0 !== c.view.window && $0 !== c.codeWindow }
                            .map { "\($0.isHidden)" } ?? []
                        return "menu_open = \(!c.menuViews().isEmpty), other_windows_hidden = [\(windows.joined(separator: ", "))]"
                    }
                    return regions
                },
                read: { c, read in
                    read.set("record", quoted("menu"))
                    read.set("kind", quoted("context"))
                    read.set("state", quoted("dismissal"))
                    read.set("menu_open_after", "\(!c.menuViews().isEmpty)")
                    read.set(
                        "outside_button_count", "\(EventLog.shared.entries.filter { $0.kind == "outside_button" }.count)")
                    read.set("dismissal_samples", c.notes["menu_dismissal"] ?? absent)
                    read.set("windows", c.windowsValue())
                },
                teardown: { c, done in c.closeMenus(done) },
                drive: { c in
                    guard let context = c.centre(c.named["context_view"]), let outside = c.centre(c.named["outside_button"])
                    else { return nil }
                    return "press \(context.x) \(context.y) 1.0; sleep 1.5; tap \(outside.x) \(outside.y)"
                }))
        return list
    }

    // MARK: P-2 fields

    func fieldText() -> UITextView {
        let textView = UITextView()
        textView.text = "Hello wrold"
        textView.font = .preferredFont(forTextStyle: .body)
        textView.spellCheckingType = .yes
        textView.autocorrectionType = .no
        textView.backgroundColor = .clear
        textView.isScrollEnabled = false
        textView.inputView = UIView()
        return textView
    }

    /// A range's first rectangle in the window.
    func textRect(_ input: UITextView, _ range: NSRange) -> CGRect? {
        guard let start = input.position(from: input.beginningOfDocument, offset: range.location),
            let end = input.position(from: start, offset: range.length),
            let textRange = input.textRange(from: start, to: end)
        else { return nil }
        let rect = input.firstRect(for: textRange)
        guard !rect.isNull, !rect.isInfinite, !rect.isEmpty else { return nil }
        return input.convert(rect, to: nil)
    }

    /// A one-pixel column from the baseline under `rect` (the line's top
    /// plus the font's ascender) to 4 points below it, at its middle.
    func underColumn(_ rect: CGRect, font: UIFont?) -> CGRect {
        let baseline = rect.minY + (font?.ascender ?? 0)
        return CGRect(x: rect.midX, y: baseline, width: 1 / screenScale, height: 4 + 1 / screenScale)
    }

    func fieldStage(part: String, fill: String) -> [MeasureRegion] {
        let backdrop = cell(x: margin, y: stageTop, width: stageWidth, height: 220, fill: fill)
        let regions = [
            MeasureRegion(name: "field", backdrop: fill, rect: { [weak backdrop] in
                guard let backdrop else { return .zero }
                return backdrop.convert(backdrop.bounds, to: nil)
            })
        ]
        if part == "focused" {
            let field = UITextField(frame: CGRect(x: barInset, y: 20, width: backdrop.bounds.width - 2 * barInset, height: 34))
            field.borderStyle = .roundedRect
            field.text = "Hello wrold"
            field.font = .preferredFont(forTextStyle: .body)
            field.inputView = UIView()
            let clear = UITextField(frame: CGRect(x: barInset, y: 90, width: backdrop.bounds.width - 2 * barInset, height: 34))
            clear.borderStyle = .roundedRect
            clear.text = "Text"
            clear.clearButtonMode = .always
            backdrop.addSubview(field)
            backdrop.addSubview(clear)
            named["field"] = field
            named["clear"] = clear
            field.becomeFirstResponder()
            return regions
        }
        let textView = fieldText()
        textView.frame = CGRect(x: barInset, y: 20, width: backdrop.bounds.width - 2 * barInset, height: 80)
        backdrop.addSubview(textView)
        named["text_view"] = textView
        textView.becomeFirstResponder()
        switch part {
        case "marked":
            textView.selectedRange = NSRange(location: ((textView.text ?? "") as NSString).length, length: 0)
            textView.setMarkedText("ka", selectedRange: NSRange(location: 2, length: 0))
        case "selection":
            if let start = textView.position(from: textView.beginningOfDocument, offset: 0),
                let end = textView.position(from: start, offset: 5)
            {
                textView.selectedTextRange = textView.textRange(from: start, to: end)
            }
        default: break
        }
        return regions
    }

    func fieldRead(_ read: SceneRead, part: String, fill: String) {
        read.set("record", quoted("field"))
        read.set("state", quoted(part))
        read.set("first_responder", firstResponderName())
        let scale = screenScale
        if part == "focused", let field = named["field"] as? UITextField {
            let layer = field.layer
            read.set("field_frame_pt", frameValue(field))
            read.set("field_border_width_pt", number(layer.borderWidth))
            read.set("field_border_color", colorValue(layer.borderColor))
            read.set("field_corner_radius_pt", number(layer.cornerRadius))
            read.set("field_is_first_responder", "\(field.isFirstResponder)")
            read.views += tree(field, label: "field", limit: 60, depth: 12)
            let frame = field.convert(field.bounds, to: nil)
            let px = 1 / scale
            pixelBox(
                "field", "top_edge", fill, CGRect(x: frame.midX, y: frame.minY - 2 * px, width: px, height: 6 * px),
                mode: "all", detail: "x = frame.midX, from 2 px above frame.minY to 3 px below")
            pixelBox(
                "field", "left_edge", fill, CGRect(x: frame.minX - 2 * px, y: frame.midY, width: 6 * px, height: px),
                mode: "all", detail: "y = frame.midY, from 2 px left of frame.minX to 3 px right")
            pixel("field", "top_edge_centre", fill, at: CGPoint(x: frame.midX, y: frame.minY + px / 2))
            pixel("field", "left_edge_centre", fill, at: CGPoint(x: frame.minX + px / 2, y: frame.midY))
            if let clear = named["clear"] as? UITextField {
                read.set("clear_button_rect_pt", rectangle(clear.clearButtonRect(forBounds: clear.bounds)))
                if let button = firstView(UIButton.self, in: clear) {
                    let traits = button.traitCollection
                    read.set("clear_button_frame_pt", frameValue(button))
                    read.set("clear_button_image_size_pt", button.currentImage.map { pair($0.size) } ?? absent)
                    read.set("clear_button_tint", colorValue(button.tintColor, traits))
                    read.views += tree(button, label: "clear_button", limit: 20)
                } else {
                    read.set("clear_button_frame_pt", absent)
                }
            }
            return
        }
        guard let textView = named["text_view"] as? UITextView else { return }
        read.set("text", quoted(textView.text ?? ""))
        read.set("text_view_frame_pt", frameValue(textView))
        read.views += tree(textView, label: "text_view", limit: 160, depth: 18)
        let ns = (textView.text ?? "") as NSString
        switch part {
        case "spelling":
            let range = ns.range(of: "wrold")
            if range.location != NSNotFound, let rect = textRect(textView, range) {
                read.set("word_rect_pt", rectangle(rect))
                pixelBox(
                    "field", "spelling_column", fill, underColumn(rect, font: textView.font), mode: "all",
                    detail: "x = the word's mid, from the baseline (line top plus the font's ascender) to 4 pt below")
            } else {
                read.set("word_rect_pt", absent)
            }
        case "marked":
            if let marked = textView.markedTextRange {
                let rect = textView.convert(textView.firstRect(for: marked), to: nil)
                read.set("marked_rect_pt", rectangle(rect))
                read.set("marked_text_style", textView.markedTextStyle.map { plist($0) } ?? absent)
                if !rect.isNull && !rect.isInfinite && !rect.isEmpty {
                    pixelBox(
                        "field", "marked_column", fill, underColumn(rect, font: textView.font), mode: "all",
                        detail: "x = the marked text's mid, from the baseline to 4 pt below")
                }
            } else {
                read.set("marked_rect_pt", absent)
            }
        case "selection":
            if let selected = textView.selectedTextRange {
                let rects = textView.selectionRects(for: selected).map { rectangle(textView.convert($0.rect, to: nil)) }
                read.set("selection_rects_pt", "[\(rects.joined(separator: ", "))]")
                read.set("selected_range", "[\(textView.selectedRange.location), \(textView.selectedRange.length)]")
            }
            read.set("tint", colorValue(textView.tintColor, textView.traitCollection))
        default: break
        }
    }

    func fieldScenes() -> [MeasureScene] {
        var list: [MeasureScene] = []
        for appearance in appearances {
            for fill in ["black", "white"] {
                for part in ["focused", "spelling", "marked", "selection"] {
                    list.append(
                        MeasureScene(
                            name: "field", part: part, backdrop: fill, appearance: appearance,
                            settle: part == "spelling" ? 3 : 1.5, settles: false,
                            setup: { c in c.fieldStage(part: part, fill: fill) },
                            read: { c, read in c.fieldRead(read, part: part, fill: fill) },
                            teardown: { c, done in
                                c.view.endEditing(true)
                                DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { done() }
                            }))
                }
            }
        }
        guard isPad else {
            reads.append("[[field_keys]]\nstate = \(absent)\nreason = \"the iPad's (a hardware keyboard), not the phone's\"\n")
            return list
        }
        list.append(
            MeasureScene(
                name: "field", part: "keys", backdrop: "system", appearance: appearances[0], settle: 0.5, settles: true,
                setup: { c in
                    let regions = c.fieldStage(part: "focused", fill: "system")
                    if let field = c.named["field"] as? UITextField {
                        field.inputView = nil
                        c.sampleEvery(0.25, for: 40, key: "field_keys") {
                            var range = absent
                            if let selected = field.selectedTextRange {
                                let start = field.offset(from: field.beginningOfDocument, to: selected.start)
                                let end = field.offset(from: field.beginningOfDocument, to: selected.end)
                                range = "[\(start), \(end)]"
                            }
                            return "selected = \(range), first_responder = \(c.firstResponderName()), "
                                + "text = \(quoted(field.text ?? ""))"
                        }
                    }
                    return regions
                },
                read: { c, read in
                    read.set("record", quoted("field"))
                    read.set("state", quoted("keys"))
                    read.set("key_samples", c.notes["field_keys"] ?? absent)
                },
                teardown: { c, done in
                    c.view.endEditing(true)
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { done() }
                },
                drive: { _ in
                    "key tab; sleep 1; key escape; sleep 1; key left; sleep 1; key right; sleep 1; key up; sleep 1; "
                        + "key down; sleep 1; key a command"
                }))
        return list
    }

    // MARK: P-3 progress

    func progressScenes() -> [MeasureScene] {
        var list: [MeasureScene] = []
        let styles: [(String, UIProgressView.Style)] = [("default", .default), ("bar", .bar)]
        for appearance in appearances {
            list.append(
                MeasureScene(
                    name: "progress", part: "styles", backdrop: "grid", appearance: appearance, settle: 1.5,
                    settles: false,
                    setup: { c in
                        let rows = styles.map { $0.0 } + ["animated"]
                        let regions = c.grid(rows: rows, height: 60, spans: true) { row, _ in
                            let style = styles.first { $0.0 == row }?.1 ?? .default
                            let progress = UIProgressView(progressViewStyle: style)
                            progress.progress = 0.5
                            return progress
                        }
                        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
                            guard let progress = c.named["animated/system"] as? UIProgressView else { return }
                            UIView.setAnimationsEnabled(true)
                            progress.setProgress(0.9, animated: true)
                            c.sampleAt([0, 0.05], key: "progress_animation") { "motion = \(motionValue(progress.layer))" }
                        }
                        return regions
                    },
                    read: { c, read in
                        read.set("record", quoted("progress"))
                        read.set("animation", c.notes["progress_animation"] ?? absent)
                        for (name, _) in styles {
                            guard let progress = c.named["\(name)/system"] else { continue }
                            read.views += c.tree(progress, label: name, limit: 30)
                            for fill in ["black", "white"] {
                                guard let shown = c.named["\(name)/\(fill)"] else { continue }
                                let frame = shown.convert(shown.bounds, to: nil)
                                c.pixel("progress", "\(name)_track", fill, at: CGPoint(x: frame.maxX - 4, y: frame.midY))
                                c.pixel("progress", "\(name)_fill", fill, at: CGPoint(x: frame.minX + 4, y: frame.midY))
                            }
                        }
                    },
                    teardown: { _, done in
                        UIView.setAnimationsEnabled(false)
                        done()
                    }))
            list.append(
                MeasureScene(
                    name: "spinner", part: "styles", backdrop: "white", appearance: appearance, settle: 4, settles: false,
                    setup: { c in
                        UIView.setAnimationsEnabled(true)
                        let regions = c.grid(rows: ["medium", "large"], height: 80, columns: ["white"]) { row, _ in
                            let spinner = UIActivityIndicatorView(style: row == "large" ? .large : .medium)
                            spinner.startAnimating()
                            return spinner
                        }
                        // Twelve draws of each over a period, once the period is read.
                        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
                            for row in ["medium", "large"] {
                                guard let spinner = c.named["\(row)/white"], let holder = spinner.superview else { continue }
                                let period = c.spinnerPeriod(spinner.layer)
                                c.notes["spinner_\(row)_period"] = period.map { precise($0) } ?? absent
                                guard let period else { continue }
                                c.sampleAt((0..<12).map { Double($0) * period / 12 }, key: "spinner_\(row)_frames") {
                                    c.drawFrame(holder, appearance: appearance.name, row: row)
                                }
                            }
                        }
                        return regions
                    },
                    read: { c, read in
                        read.set("record", quoted("spinner"))
                        for row in ["medium", "large"] {
                            guard let spinner = c.named["\(row)/white"] else { continue }
                            read.set("\(row)_period_s", c.notes["spinner_\(row)_period"] ?? absent)
                            read.set("\(row)_layers", c.spinnerLayers(spinner.layer))
                            read.set("\(row)_animations", "[\(layerAnimations(spinner.layer, path: "0").joined(separator: ", "))]")
                            read.set("\(row)_frames", c.notes["spinner_\(row)_frames"] ?? absent)
                            read.views += c.tree(spinner, label: row, limit: 40)
                        }
                    },
                    teardown: { _, done in
                        UIView.setAnimationsEnabled(false)
                        done()
                    }))
        }
        return list
    }

    /// The duration of the first repeating animation in a layer tree.
    func spinnerPeriod(_ layer: CALayer) -> Double? {
        for key in layer.animationKeys() ?? [] {
            if let animation = layer.animation(forKey: key), animation.repeatCount > 1, animation.duration > 0 {
                return animation.duration
            }
        }
        for sublayer in layer.sublayers ?? [] {
            if let period = spinnerPeriod(sublayer) { return period }
        }
        return nil
    }

    /// Every layer of the tree (at most 80): replicator values where it is a
    /// CAReplicatorLayer, bounds, position, corner radius, fill, opacity.
    func spinnerLayers(_ root: CALayer) -> String {
        var lines: [String] = []
        func visit(_ layer: CALayer, path: String) {
            guard lines.count < 80 else { return }
            var fields = [
                "layer = \(quoted(path))", "class = \(quoted(String(describing: type(of: layer))))",
                "bounds_pt = \(rectangle(layer.bounds))",
                "position_pt = [\(number(layer.position.x)), \(number(layer.position.y))]",
                "corner_radius_pt = \(number(layer.cornerRadius))", "background = \(colorValue(layer.backgroundColor))",
                "opacity = \(precise(Double(layer.opacity)))",
            ]
            if let replicator = layer as? CAReplicatorLayer {
                let t = replicator.instanceTransform
                fields += [
                    "instance_count = \(replicator.instanceCount)",
                    "instance_delay_s = \(precise(replicator.instanceDelay))",
                    "instance_transform = [\([t.m11, t.m12, t.m21, t.m22, t.m41, t.m42].map { precise(Double($0)) }.joined(separator: ", "))]",
                    "instance_alpha_offset = \(precise(Double(replicator.instanceAlphaOffset)))",
                ]
            }
            if let shape = layer as? CAShapeLayer {
                fields += [
                    "fill = \(colorValue(shape.fillColor))", "stroke = \(colorValue(shape.strokeColor))",
                    "line_width_pt = \(number(shape.lineWidth))",
                    "path_bounds_pt = \(shape.path.map { rectangle($0.boundingBox) } ?? absent)",
                ]
            }
            lines.append("{ \(fields.joined(separator: ", ")) }")
            for (index, sublayer) in (layer.sublayers ?? []).enumerated() { visit(sublayer, path: "\(path).\(index)") }
        }
        visit(root, path: "0")
        return "[\(lines.joined(separator: ", "))]"
    }

    /// Draws `holder` (the spinner's white cell) now to frames/, and names
    /// the file.
    func drawFrame(_ holder: UIView, appearance: String, row: String) -> String {
        let format = UIGraphicsImageRendererFormat(for: holder.traitCollection)
        format.scale = screenScale
        format.opaque = true
        format.preferredRange = .standard
        var drawn = false
        let image = UIGraphicsImageRenderer(bounds: holder.bounds, format: format).image { _ in
            drawn = holder.drawHierarchy(in: holder.bounds, afterScreenUpdates: false)
        }
        let index = notes["spinner_\(row)_frame_count"].flatMap { Int($0) } ?? 0
        notes["spinner_\(row)_frame_count"] = "\(index + 1)"
        let name = "frames/\(appearance)/spinner/\(row)/\(index).png"
        write(image, to: name)
        return "file = \(quoted(name)), drawn = \(drawn), media_time_s = \(precise(CACurrentMediaTime()))"
    }

    // MARK: P-4 scroll

    func indicators(_ scroll: UIScrollView) -> [UIView] {
        scroll.subviews.filter { String(describing: type(of: $0)).contains("ScrollIndicator") }
    }

    func indicatorValue(_ scroll: UIScrollView) -> String {
        let shown = indicators(scroll).map { indicator -> String in
            let child = indicator.subviews.first
            let layer = indicator.layer.presentation() ?? indicator.layer
            return "{ class = \(quoted(String(describing: type(of: indicator)))), frame_pt = \(frameValue(indicator)), "
                + "alpha = \(number(indicator.alpha)), presentation_opacity = \(precise(Double(layer.opacity))), "
                + "child_background = \(hexOf(child?.backgroundColor, indicator.traitCollection)), "
                + "background = \(hexOf(indicator.backgroundColor, indicator.traitCollection)) }"
        }
        return "[\(shown.joined(separator: ", "))]"
    }

    func scrollView(height: CGFloat, ratio: CGFloat, style: UIScrollView.IndicatorStyle) -> UIScrollView {
        let scroll = UIScrollView()
        scroll.indicatorStyle = style
        scroll.backgroundColor = .clear
        let content = UIView(frame: CGRect(x: 0, y: 0, width: 10, height: height * ratio))
        content.backgroundColor = .clear
        scroll.addSubview(content)
        scroll.contentSize = CGSize(width: 10, height: height * ratio)
        scroll.heightAnchor.constraint(equalToConstant: height).isActive = true
        return scroll
    }

    func scrollScenes() -> [MeasureScene] {
        var list: [MeasureScene] = []
        let ratios: [(String, CGFloat)] = [
            ("1.01", 1.01), ("1.5", 1.5), ("2", 2), ("5", 5), ("20", 20), ("100", 100), ("1000", 1000),
        ]
        let styles: [(String, UIScrollView.IndicatorStyle)] = [("default", .default), ("black", .black), ("white", .white)]
        let flashRead: @MainActor (MeasureController, SceneRead, [String], String, String) -> Void = {
            c, read, rows, part, appearance in
            read.set("record", quoted("scroll"))
            for row in rows {
                for fill in measureFills.map({ $0.name }) {
                    guard let scroll = c.named["\(row)/\(fill)"] as? UIScrollView else { continue }
                    read.set("\(row)_\(fill)_indicators", c.indicatorValue(scroll))
                    read.set("\(row)_\(fill)_content_size_pt", pair(scroll.contentSize))
                    for (index, indicator) in c.indicators(scroll).enumerated() where fill != "system" {
                        let frame = indicator.convert(indicator.bounds, to: nil)
                        c.pixel(
                            "scroll", "\(row)_indicator_\(index)", fill, at: CGPoint(x: frame.midX, y: frame.midY),
                            source: "draw")
                    }
                }
            }
            c.takeDrawnSamples(scene: "scroll", part: part, appearance: appearance)
        }
        for appearance in appearances {
            for (name, ratio) in ratios {
                list.append(
                    MeasureScene(
                        name: "scroll", part: "ratio_\(name)", backdrop: "grid", appearance: appearance, settle: 0.3,
                        settles: false,
                        setup: { c in
                            let regions = c.grid(rows: ["default"], height: 400, spans: true) { _, _ in
                                c.scrollView(height: 400, ratio: ratio, style: .default)
                            }
                            c.view.layoutIfNeeded()
                            for fill in measureFills.map({ $0.name }) {
                                (c.named["default/\(fill)"] as? UIScrollView)?.flashScrollIndicators()
                            }
                            return regions
                        },
                        read: { c, read in
                            read.set("ratio", "\(ratio)")
                            flashRead(c, read, ["default"], "ratio_\(name)", appearance.name)
                        }, teardown: nil))
            }
            list.append(
                MeasureScene(
                    name: "scroll", part: "styles", backdrop: "grid", appearance: appearance, settle: 0.3, settles: false,
                    setup: { c in
                        let height = c.rowHeight(3, limit: 200)
                        let regions = c.grid(rows: styles.map { $0.0 }, height: height, spans: true) { row, _ in
                            c.scrollView(height: height, ratio: 5, style: styles.first { $0.0 == row }?.1 ?? .default)
                        }
                        c.view.layoutIfNeeded()
                        for (row, _) in styles {
                            for fill in measureFills.map({ $0.name }) {
                                (c.named["\(row)/\(fill)"] as? UIScrollView)?.flashScrollIndicators()
                            }
                        }
                        return regions
                    },
                    read: { c, read in flashRead(c, read, styles.map { $0.0 }, "styles", appearance.name) },
                    teardown: nil))
        }
        let light = appearances[0]
        let single: @MainActor (MeasureController, CGFloat) -> [MeasureRegion] = { c, ratio in
            let backdrop = c.cell(x: margin, y: c.stageTop, width: 300, height: 400, fill: "system")
            let scroll = c.scrollView(height: 400, ratio: ratio, style: .default)
            scroll.translatesAutoresizingMaskIntoConstraints = true
            scroll.frame = backdrop.bounds
            backdrop.addSubview(scroll)
            c.named["scroll"] = scroll
            return [
                MeasureRegion(name: "scroll", backdrop: "system", rect: { [weak backdrop] in
                    guard let backdrop else { return .zero }
                    return backdrop.convert(backdrop.bounds, to: nil)
                })
            ]
        }
        list.append(
            MeasureScene(
                name: "scroll", part: "fade", backdrop: "system", appearance: light, settle: 3.5, settles: false,
                setup: { c in
                    let regions = single(c, 2)
                    UIView.setAnimationsEnabled(true)
                    if let scroll = c.named["scroll"] as? UIScrollView {
                        scroll.flashScrollIndicators()
                        c.notes["fade_animations"] = "[\(layerAnimations(scroll.layer, path: "0").joined(separator: ", "))]"
                        c.sampleEvery(0.05, for: 3, key: "fade") { "indicators = \(c.indicatorValue(scroll))" }
                    }
                    return regions
                },
                read: { c, read in
                    read.set("record", quoted("scroll"))
                    read.set("fade_animations_at_flash", c.notes["fade_animations"] ?? absent)
                    read.set("fade", c.notes["fade"] ?? absent)
                },
                teardown: { _, done in
                    UIView.setAnimationsEnabled(false)
                    done()
                }))
        list.append(
            MeasureScene(
                name: "scroll", part: "drag", backdrop: "system", appearance: light, settle: 0.5, settles: true,
                setup: { c in
                    let regions = single(c, 5)
                    UIView.setAnimationsEnabled(true)
                    if let scroll = c.named["scroll"] as? UIScrollView {
                        scroll.flashScrollIndicators()
                        c.sampleEvery(0.1, for: 30, key: "drag") {
                            "touches_down = \(EventLog.shared.touchesDown), offset_pt = \(pair(CGSize(width: scroll.contentOffset.x, height: scroll.contentOffset.y))), indicators = \(c.indicatorValue(scroll))"
                        }
                    }
                    return regions
                },
                read: { c, read in
                    read.set("record", quoted("scroll"))
                    read.set("drag", c.notes["drag"] ?? absent)
                },
                teardown: { _, done in
                    UIView.setAnimationsEnabled(false)
                    done()
                },
                drive: { c in
                    guard let scroll = c.named["scroll"] as? UIScrollView else { return nil }
                    let frame = scroll.convert(scroll.bounds, to: nil)
                    let x = number(frame.maxX - 3)
                    return "pressdrag \(x) \(number(frame.minY + 40)) \(x) \(number(frame.minY + 240)) 1.0"
                }))
        list.append(
            MeasureScene(
                name: "scroll", part: "bounce", backdrop: "system", appearance: light, settle: 0.5, settles: true,
                setup: { c in
                    let regions = single(c, 5)
                    UIView.setAnimationsEnabled(true)
                    if let scroll = c.named["scroll"] as? UIScrollView {
                        c.sampleEvery(0.016, for: 25, key: "bounce") {
                            "touches_down = \(EventLog.shared.touchesDown), offset_y_pt = \(number(scroll.contentOffset.y))"
                        }
                    }
                    return regions
                },
                read: { c, read in
                    read.set("record", quoted("scroll"))
                    read.set("bounce", c.notes["bounce"] ?? absent)
                },
                teardown: { _, done in
                    UIView.setAnimationsEnabled(false)
                    done()
                },
                drive: { c in
                    guard let scroll = c.named["scroll"] as? UIScrollView else { return nil }
                    let frame = scroll.convert(scroll.bounds, to: nil)
                    let x = number(frame.midX)
                    return "drag \(x) \(number(frame.minY + 40)) \(x) \(number(frame.minY + 240)) 0.1 0"
                }))
        list.append(
            MeasureScene(
                name: "scroll", part: "chaining", backdrop: "system", appearance: light, settle: 0.5, settles: true,
                setup: { c in
                    let regions = single(c, 2)
                    UIView.setAnimationsEnabled(true)
                    if let outer = c.named["scroll"] as? UIScrollView {
                        let inner = UIScrollView(frame: CGRect(x: 20, y: 100, width: 260, height: 150))
                        inner.contentSize = CGSize(width: 260, height: 450)
                        inner.contentOffset = CGPoint(x: 0, y: 300)
                        inner.backgroundColor = .secondarySystemBackground
                        outer.addSubview(inner)
                        c.named["inner"] = inner
                        c.sampleEvery(0.1, for: 25, key: "chaining") {
                            "outer_offset_y_pt = \(number(outer.contentOffset.y)), inner_offset_y_pt = \(number(inner.contentOffset.y))"
                        }
                    }
                    return regions
                },
                read: { c, read in
                    read.set("record", quoted("scroll"))
                    read.set("chaining", c.notes["chaining"] ?? absent)
                    read.set("inner_frame_pt", c.frameValue(c.named["inner"]))
                },
                teardown: { _, done in
                    UIView.setAnimationsEnabled(false)
                    done()
                },
                drive: { c in
                    guard let inner = c.named["inner"] else { return nil }
                    let frame = inner.convert(inner.bounds, to: nil)
                    let x = number(frame.midX)
                    return "drag \(x) \(number(frame.maxY - 20)) \(x) \(number(frame.minY + 10)) 0.1 0"
                }))
        return list
    }

    // MARK: P-5 modals

    func alertMessage(_ lines: Int) -> String? {
        lines == 0 ? nil : Array(repeating: "Line", count: lines).joined(separator: "\n")
    }

    func modalScenes() -> [MeasureScene] {
        var list: [MeasureScene] = []
        let light = appearances[0]
        for lines in 0...6 {
            list.append(
                MeasureScene(
                    name: "alert_placement", part: lines == 0 ? "title_only" : "lines_\(lines)", backdrop: "system",
                    appearance: light, settle: 1.5, settles: true,
                    setup: { c in
                        let alert = UIAlertController(title: "Title", message: c.alertMessage(lines), preferredStyle: .alert)
                        alert.addAction(UIAlertAction(title: "OK", style: .default))
                        c.presentForScene(alert)
                        return [c.wholeRegion("alert", "system")]
                    },
                    read: { c, read in
                        read.set("record", quoted("alert_placement"))
                        read.set("message_lines", "\(lines)")
                        guard let shown = c.presentedForScene?.view else { return }
                        let scale = c.screenScale
                        let frame = shown.convert(shown.bounds, to: nil)
                        let safe = c.view.safeAreaLayoutGuide.layoutFrame
                        read.set("frame_pt", rectangle(frame))
                        read.set("top_pt", number(frame.minY))
                        read.set("top_px", number(frame.minY * scale))
                        read.set("height_px", number(frame.height * scale))
                        read.set("safe_area_pt", rectangle(safe))
                        read.set("centre_unrounded_px", number(safe.midY * scale))
                        read.set("top_unrounded_px", number(safe.midY * scale - frame.height * scale / 2))
                        read.views += c.tree(shown, label: "alert", limit: 60, depth: 14)
                    },
                    teardown: { c, done in c.dismissPresented(done) }))
        }
        let roleSets: [(String, [(String, UIAlertAction.Style)])] = [
            ("three", [("Cancel", .cancel), ("Delete", .destructive), ("Default", .default)]),
            ("two", [("Cancel", .cancel), ("OK", .default)]),
        ]
        for appearance in appearances {
            for (setName, actions) in roleSets {
                for fill in ["black", "white"] {
                    list.append(
                        MeasureScene(
                            name: "alert_roles", part: setName, backdrop: fill, appearance: appearance, settle: 1.5,
                            settles: true,
                            setup: { c in
                                _ = c.cell(x: 0, y: 0, width: c.view.bounds.width, height: c.view.bounds.height, fill: fill)
                                let alert = UIAlertController(title: "Title", message: "Message", preferredStyle: .alert)
                                for (title, style) in actions { alert.addAction(UIAlertAction(title: title, style: style)) }
                                c.presentForScene(alert)
                                return [c.wholeRegion("alert", fill)]
                            },
                            read: { c, read in
                                read.set("record", quoted("alert_roles"))
                                read.set("added", "[\(actions.map { quoted($0.0) }.joined(separator: ", "))]")
                                guard let shown = c.presentedForScene?.view else { return }
                                read.views += c.tree(shown, label: "alert", limit: 120, depth: 20)
                                var order: [(String, CGRect)] = []
                                func visit(_ view: UIView) {
                                    if let label = view as? UILabel, let text = label.text,
                                        actions.contains(where: { $0.0 == text })
                                    {
                                        let frame = label.convert(label.bounds, to: nil)
                                        order.append((text, frame))
                                        c.pixelBox("alert_roles", "label_\(text)", fill, frame, mode: "darkest")
                                    }
                                    view.subviews.forEach(visit)
                                }
                                visit(shown)
                                let sorted = order.sorted { ($0.1.minY, $0.1.minX) < ($1.1.minY, $1.1.minX) }
                                read.set(
                                    "action_labels",
                                    "[\(sorted.map { "{ text = \(quoted($0.0)), frame_pt = \(rectangle($0.1)) }" }.joined(separator: ", "))]")
                            },
                            teardown: { c, done in c.dismissPresented(done) }))
                }
            }
            let sheets: [(String, UIModalPresentationStyle, [UISheetPresentationController.Detent], Bool)] = [
                ("page_medium", .pageSheet, [.medium()], false), ("page_large_grabber", .pageSheet, [.large()], true),
                ("form", .formSheet, [.large()], false),
            ]
            for (name, style, detents, grabber) in sheets {
                list.append(
                    MeasureScene(
                        name: "sheet", part: name, backdrop: "system", appearance: appearance, settle: 1.5, settles: true,
                        setup: { c in
                            let content = UIViewController()
                            content.view.backgroundColor = .systemBackground
                            content.modalPresentationStyle = style
                            if let sheet = content.sheetPresentationController {
                                sheet.detents = detents
                                sheet.prefersGrabberVisible = grabber
                            }
                            c.presentForScene(content)
                            return [c.wholeRegion("sheet", "system")]
                        },
                        read: { c, read in
                            read.set("record", quoted("sheet"))
                            guard let presented = c.presentedForScene else { return }
                            read.set("frame_pt", c.frameValue(presented.view))
                            read.set("modal_presentation_style", "\(presented.modalPresentationStyle.rawValue)")
                            read.set("corner_radius_pt", number(presented.view.layer.cornerRadius))
                            if let sheet = presented.sheetPresentationController {
                                read.set("preferred_corner_radius_pt", sheet.preferredCornerRadius.map { number($0) } ?? absent)
                                read.set("selected_detent", sheet.selectedDetentIdentifier.map { quoted($0.rawValue) } ?? absent)
                            }
                            if let container = presented.presentationController?.containerView {
                                read.views += c.tree(container, label: "container", limit: 160, depth: 16)
                            }
                        },
                        teardown: { c, done in c.dismissPresented(done) }))
            }
            let directions: [(String, UIPopoverArrowDirection)] = [("up", .up), ("down", .down)]
            for (name, direction) in directions {
                list.append(
                    MeasureScene(
                        name: "popover", part: "arrow_\(name)", backdrop: "system", appearance: appearance, settle: 1.5,
                        settles: true,
                        setup: { c in
                            var configuration = UIButton.Configuration.gray()
                            configuration.title = "Source"
                            let source = UIButton(configuration: configuration)
                            c.view.addSubview(source)
                            source.sizeToFit()
                            let y = direction == .up ? c.stageTop + 40 : c.view.bounds.height - c.view.safeAreaInsets.bottom - 80
                            source.frame.origin = CGPoint(x: 0, y: y)
                            c.named["source"] = source
                            let content = UIViewController()
                            let label = UILabel()
                            label.text = "Popover"
                            label.font = .preferredFont(forTextStyle: .body)
                            label.sizeToFit()
                            content.view.addSubview(label)
                            content.preferredContentSize = CGSize(width: 220, height: 120)
                            content.modalPresentationStyle = .popover
                            if let popover = content.popoverPresentationController {
                                popover.sourceView = source
                                popover.sourceRect = source.bounds
                                popover.permittedArrowDirections = direction
                                popover.delegate = c
                            }
                            c.presentForScene(content)
                            return [c.wholeRegion("popover", "system")]
                        },
                        read: { c, read in
                            read.set("record", quoted("popover"))
                            read.set("source_frame_pt", c.frameValue(c.named["source"]))
                            guard let presented = c.presentedForScene else { return }
                            read.set("content_frame_pt", c.frameValue(presented.view))
                            read.set(
                                "arrow_direction",
                                presented.popoverPresentationController.map { "\($0.arrowDirection.rawValue)" } ?? absent)
                            if let container = presented.presentationController?.containerView {
                                read.views += c.tree(container, label: "container", limit: 160, depth: 18)
                            }
                        },
                        teardown: { c, done in c.dismissPresented(done) }))
            }
        }
        for kind in ["alert", "action_sheet", "sheet", "popover"] {
            list.append(
                MeasureScene(
                    name: "modal_animation", part: kind, backdrop: "system", appearance: light, settle: 1.5, settles: true,
                    setup: { c in
                        UIView.setAnimationsEnabled(true)
                        let presented: UIViewController
                        switch kind {
                        case "alert", "action_sheet":
                            let alert = UIAlertController(
                                title: "Title", message: "Message", preferredStyle: kind == "alert" ? .alert : .actionSheet)
                            alert.addAction(UIAlertAction(title: "OK", style: .default))
                            alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
                            if let popover = alert.popoverPresentationController {
                                popover.sourceView = c.view
                                popover.sourceRect = CGRect(x: c.view.bounds.midX, y: c.view.bounds.midY, width: 1, height: 1)
                            }
                            presented = alert
                        case "popover":
                            let content = UIViewController()
                            content.preferredContentSize = CGSize(width: 220, height: 120)
                            content.modalPresentationStyle = .popover
                            if let popover = content.popoverPresentationController {
                                popover.sourceView = c.view
                                popover.sourceRect = CGRect(x: c.view.bounds.midX, y: c.stageTop + 40, width: 1, height: 1)
                                popover.permittedArrowDirections = .up
                                popover.delegate = c
                            }
                            presented = content
                        default:
                            let content = UIViewController()
                            content.view.backgroundColor = .systemBackground
                            content.modalPresentationStyle = .pageSheet
                            presented = content
                        }
                        c.presentedForScene = presented
                        c.present(presented, animated: true)
                        c.sampleAt([0, 0.02, 0.1], key: "present") {
                            "window = \(presented.view.window.map { motionValue($0.layer) } ?? absent)"
                        }
                        return [c.wholeRegion(kind, "system")]
                    },
                    read: { c, read in
                        read.set("record", quoted("modal_animation"))
                        read.set("phase", quoted("present"))
                        read.set("samples", c.notes["present"] ?? absent)
                    },
                    teardown: { c, done in
                        guard let presented = c.presentedForScene else {
                            UIView.setAnimationsEnabled(false)
                            done()
                            return
                        }
                        let window = presented.view.window
                        c.dismiss(animated: true)
                        c.sampleAt([0, 0.02, 0.1], key: "dismiss") { "window = \(window.map { motionValue($0.layer) } ?? absent)" }
                        DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) {
                            let read = SceneRead()
                            read.set("scene", quoted("modal_animation"))
                            read.set("part", quoted(kind))
                            read.set("record", quoted("modal_animation"))
                            read.set("phase", quoted("dismiss"))
                            read.set("samples", c.notes["dismiss"] ?? absent)
                            c.reads.append("[[scene_read]]\n" + read.fields.joined(separator: "\n") + "\n\n")
                            UIView.setAnimationsEnabled(false)
                            done()
                        }
                    }))
        }
        return list
    }

    // MARK: P-6 motion

    func motionScene(
        _ control: String, _ make: @escaping @MainActor (MeasureController) -> UIView,
        then start: @escaping @MainActor (MeasureController, UIView) -> Void, settle: Double,
        drive: (@MainActor (MeasureController) -> String?)? = nil
    ) -> MeasureScene {
        MeasureScene(
            name: "motion", part: control, backdrop: "system", appearance: appearances[0], settle: settle, settles: false,
            setup: { c in
                UIView.setAnimationsEnabled(true)
                let backdrop = c.cell(x: margin, y: c.stageTop, width: c.stageWidth, height: 300, fill: "system")
                let shown = make(c)
                shown.translatesAutoresizingMaskIntoConstraints = false
                backdrop.addSubview(shown)
                NSLayoutConstraint.activate([
                    shown.centerXAnchor.constraint(equalTo: backdrop.centerXAnchor),
                    shown.centerYAnchor.constraint(equalTo: backdrop.centerYAnchor),
                ])
                c.named["control"] = shown
                backdrop.layoutIfNeeded()
                start(c, shown)
                return [
                    MeasureRegion(name: control, backdrop: "system", rect: { [weak backdrop] in
                        guard let backdrop else { return .zero }
                        return backdrop.convert(backdrop.bounds, to: nil)
                    })
                ]
            },
            read: { c, read in
                read.set("record", quoted("motion"))
                read.set("control", quoted(control))
                for key in c.notes.keys.sorted() where key.hasPrefix("change_") {
                    read.set(key, c.notes[key] ?? absent)
                }
            },
            teardown: { _, done in
                UIView.setAnimationsEnabled(false)
                done()
            },
            drive: drive)
    }

    /// The control's animations 0 and 30 ms from now, as notes["change_<name>"].
    func recordChange(_ name: String, _ layer: @escaping @MainActor () -> CALayer?) {
        sampleAt([0, 0.03], key: "change_\(name)") { "motion = \(layer().map { motionValue($0) } ?? absent)" }
    }

    func motionScenes() -> [MeasureScene] {
        let notes = EventNotes()
        var list: [MeasureScene] = []
        list.append(
            motionScene(
                "switch", { _ in UISwitch() },
                then: { c, shown in
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
                        (shown as? UISwitch)?.setOn(true, animated: true)
                        c.recordChange("set_on") { shown.layer }
                    }
                }, settle: 1.5))
        list.append(
            motionScene(
                "segmented_control",
                { c in
                    let control = UISegmentedControl(items: ["One", "Two", "Three"])
                    control.selectedSegmentIndex = 0
                    control.addAction(
                        UIAction { [weak c, weak control] _ in
                            guard let c, let control else { return }
                            EventLog.shared.note("value_changed", "segment \(control.selectedSegmentIndex)")
                            c.recordChange("value_changed") { control.layer }
                        }, for: .valueChanged)
                    c.kept.append(notes)
                    return control
                }, then: { _, _ in }, settle: 0.5,
                drive: { c in
                    guard let control = c.named["control"] else { return nil }
                    let frame = control.convert(control.bounds, to: nil)
                    return "tap \(number(frame.minX + frame.width * 5 / 6)) \(number(frame.midY))"
                }))
        list.append(
            motionScene(
                "button",
                { c in
                    var configuration = UIButton.Configuration.gray()
                    configuration.title = "Button"
                    let button = UIButton(configuration: configuration)
                    button.addAction(
                        UIAction { [weak c, weak button] _ in
                            guard let c, let button else { return }
                            c.recordChange("touch_down") { button.layer }
                        }, for: .touchDown)
                    button.addAction(
                        UIAction { [weak c, weak button] _ in
                            guard let c, let button else { return }
                            c.recordChange("touch_up") { button.layer }
                        }, for: .touchUpInside)
                    return button
                }, then: { _, _ in }, settle: 1.0,
                drive: { c in c.centre(c.named["control"]).map { "press \($0.x) \($0.y) 0.5" } }))
        list.append(
            motionScene(
                "outline",
                { _ in
                    let items = ["Header", "Item one", "Item two"]
                    let view = listView(.sidebar, items: items, headerFirst: true) { cell, item in
                        var content = cell.defaultContentConfiguration()
                        content.text = item
                        cell.contentConfiguration = content
                        if item == items.first {
                            cell.accessories = [.outlineDisclosure(options: UICellAccessory.OutlineDisclosureOptions(style: .header))]
                        }
                    }
                    view.widthAnchor.constraint(equalToConstant: 300).isActive = true
                    view.heightAnchor.constraint(equalToConstant: 160).isActive = true
                    if let source = view.source as? UICollectionViewDiffableDataSource<Int, String> {
                        var section = NSDiffableDataSourceSectionSnapshot<String>()
                        section.append(["Header"])
                        section.append(["Item one", "Item two"], to: "Header")
                        source.apply(section, to: 0, animatingDifferences: false)
                    }
                    return view
                },
                then: { c, shown in
                    guard let list = shown as? ListView,
                        let source = list.source as? UICollectionViewDiffableDataSource<Int, String>
                    else { return }
                    for (delay, expand) in [(0.5, true), (1.5, false)] {
                        DispatchQueue.main.asyncAfter(deadline: .now() + delay) {
                            var section = source.snapshot(for: 0)
                            if expand { section.expand(["Header"]) } else { section.collapse(["Header"]) }
                            source.apply(section, to: 0, animatingDifferences: true)
                            c.recordChange(expand ? "expand" : "collapse") { list.layer }
                        }
                    }
                }, settle: 2.5))
        list.append(
            motionScene(
                "theme", { _ in
                    var configuration = UIButton.Configuration.filled()
                    configuration.title = "Button"
                    return UIButton(configuration: configuration)
                },
                then: { c, _ in
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
                        c.view.window?.overrideUserInterfaceStyle = .dark
                        c.recordChange("light_to_dark") { c.view.window?.layer }
                    }
                }, settle: 1.5))
        return list
    }

    // MARK: P-7 timing

    func timingScene(
        _ part: String, make: @escaping @MainActor (MeasureController, UIView) -> Void,
        derive: @escaping @MainActor (MeasureController, SceneRead) -> Void,
        drive: @escaping @MainActor (MeasureController) -> String?
    ) -> MeasureScene {
        MeasureScene(
            name: "timing", part: part, backdrop: "system", appearance: appearances[0], settle: 0.5, settles: true,
            setup: { c in
                let backdrop = c.cell(x: margin, y: c.stageTop, width: c.stageWidth, height: 360, fill: "system")
                make(c, backdrop)
                return [
                    MeasureRegion(name: part, backdrop: "system", rect: { [weak backdrop] in
                        guard let backdrop else { return .zero }
                        return backdrop.convert(backdrop.bounds, to: nil)
                    })
                ]
            },
            read: { c, read in
                read.set("record", quoted("timing"))
                read.set("case", quoted(part))
                read.set("events", c.eventsValue())
                derive(c, read)
            },
            teardown: nil, drive: drive)
    }

    /// The touch sequences of the log (a began to its ended), with the app
    /// events between each began and the next.
    func touchSequences() -> [(began: Double, ended: Double?, events: [EventLog.Entry])] {
        let entries = EventLog.shared.entries
        var sequences: [(began: Double, ended: Double?, events: [EventLog.Entry])] = []
        for entry in entries {
            if entry.kind == "touch" && entry.phase == "began" {
                sequences.append((entry.time, nil, []))
            } else if entry.kind == "touch" && (entry.phase == "ended" || entry.phase == "cancelled"),
                let last = sequences.indices.last, sequences[last].ended == nil
            {
                sequences[last].ended = entry.time
            } else if entry.kind != "touch" && entry.kind != "press", let last = sequences.indices.last {
                sequences[last].events.append(entry)
            }
        }
        return sequences
    }

    func holdsValue(_ kind: String, _ holds: [Double]) -> String {
        let sequences = touchSequences()
        let values = sequences.enumerated().map { index, sequence -> String in
            let held = sequence.ended.map { precise($0 - sequence.began) } ?? absent
            let count = sequence.events.filter { $0.kind == kind }.count
            let asked = holds.indices.contains(index) ? precise(holds[index]) : absent
            return "{ asked_s = \(asked), held_s = \(held), \(kind)_count = \(count) }"
        }
        return "[\(values.joined(separator: ", "))]"
    }

    func timingScenes() -> [MeasureScene] {
        let notes = EventNotes()
        let holds = [0.3, 0.6, 1.0, 3.0, 8.0]
        var list: [MeasureScene] = []
        list.append(
            timingScene(
                "button_hold",
                make: { c, backdrop in
                    var configuration = UIButton.Configuration.gray()
                    configuration.title = "Hold"
                    let button = UIButton(configuration: configuration)
                    button.addTarget(notes, action: #selector(EventNotes.primaryAction(_:)), for: .primaryActionTriggered)
                    backdrop.addSubview(button)
                    button.sizeToFit()
                    button.center = CGPoint(x: backdrop.bounds.midX, y: backdrop.bounds.midY)
                    c.named["control"] = button
                    c.kept.append(notes)
                    // After each touch ends: whether the button stays highlighted or a menu shows.
                    EventLog.shared.observer = { [weak c, weak button] entry in
                        guard let c, entry.kind == "touch", entry.phase == "ended" else { return }
                        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
                            EventLog.shared.note(
                                "after_release",
                                "highlighted \(button?.isHighlighted ?? false) menu \(!c.menuViews().isEmpty)")
                        }
                    }
                },
                derive: { c, read in
                    EventLog.shared.observer = nil
                    read.set("holds", c.holdsValue("primary_action", holds))
                },
                drive: { c in
                    c.centre(c.named["control"]).map { point in
                        holds.map { "press \(point.x) \(point.y) \($0)" }.joined(separator: "; sleep 1.5; ")
                    }
                }))
        list.append(
            timingScene(
                "row_hold",
                make: { c, backdrop in
                    let view = listView(.insetGrouped, items: ["Row"]) { cell, item in
                        var content = cell.defaultContentConfiguration()
                        content.text = item
                        cell.contentConfiguration = content
                    }
                    fill(view, ["Row"], outline: false)
                    view.delegate = notes
                    view.frame = CGRect(x: 0, y: 100, width: backdrop.bounds.width, height: 100)
                    backdrop.addSubview(view)
                    c.named["list"] = view
                    c.kept.append(notes)
                },
                derive: { c, read in read.set("holds", c.holdsValue("did_select", holds)) },
                drive: { c in
                    guard let list = c.named["list"] as? UICollectionView, let cell = firstCell(list) else { return nil }
                    return c.centre(cell).map { point in
                        holds.map { "press \(point.x) \(point.y) \($0)" }.joined(separator: "; sleep 1.5; ")
                    }
                }))
        let gaps = stride(from: 0.15, through: 0.601, by: 0.05).map { $0 }
        list.append(
            timingScene(
                "double_tap",
                make: { c, backdrop in
                    let target = UIView(frame: CGRect(x: backdrop.bounds.midX - 100, y: 80, width: 200, height: 200))
                    target.backgroundColor = .secondarySystemBackground
                    let double = UITapGestureRecognizer(target: notes, action: #selector(EventNotes.doubleTap(_:)))
                    double.numberOfTapsRequired = 2
                    let single = UITapGestureRecognizer(target: notes, action: #selector(EventNotes.singleTap(_:)))
                    single.require(toFail: double)
                    target.addGestureRecognizer(double)
                    target.addGestureRecognizer(single)
                    backdrop.addSubview(target)
                    c.named["control"] = target
                    c.kept.append(notes)
                },
                derive: { c, read in
                    // The pairs of touches: the gap from the first's end to the
                    // second's start, and what fired after the second.
                    let sequences = c.touchSequences()
                    var pairs: [String] = []
                    var recognised: [Double] = []
                    var missed: [Double] = []
                    for index in stride(from: 0, to: sequences.count - 1, by: 2) {
                        let first = sequences[index]
                        let second = sequences[index + 1]
                        let gap = first.ended.map { second.began - $0 }
                        let fired = (first.events + second.events).map { $0.kind }.filter { $0.hasPrefix("tap_") }
                        let double = fired.contains("tap_double")
                        if let gap { if double { recognised.append(gap) } else { missed.append(gap) } }
                        let asked = gaps.indices.contains(index / 2) ? precise(gaps[index / 2]) : absent
                        pairs.append(
                            "{ asked_sleep_s = \(asked), began_to_began_s = \(precise(second.began - first.began)), "
                                + "ended_to_began_s = \(gap.map(precise) ?? absent), "
                                + "fired = [\(fired.map(quoted).joined(separator: ", "))] }")
                    }
                    read.set("pairs", "[\(pairs.joined(separator: ", "))]")
                    read.set("longest_recognised_gap_s", recognised.max().map(precise) ?? absent)
                    read.set("shortest_missed_gap_s", missed.min().map(precise) ?? absent)
                },
                drive: { c in
                    c.centre(c.named["control"]).map { point in
                        gaps.map { "tappair \(point.x) \(point.y) \(precise($0))" }.joined(separator: "; sleep 1.5; ")
                            + "; sleep 1.5; doubletap \(point.x) \(point.y)"
                    }
                }))
        let distances = stride(from: 2, through: 20, by: 2).map { CGFloat($0) }
        list.append(
            timingScene(
                "pan",
                make: { c, backdrop in
                    let target = UIView(frame: CGRect(x: 20, y: 80, width: backdrop.bounds.width - 40, height: 200))
                    target.backgroundColor = .secondarySystemBackground
                    target.addGestureRecognizer(UIPanGestureRecognizer(target: notes, action: #selector(EventNotes.pan(_:))))
                    backdrop.addSubview(target)
                    c.named["control"] = target
                    c.kept.append(notes)
                },
                derive: { c, read in
                    let sequences = c.touchSequences()
                    var drags: [String] = []
                    var least: CGFloat?
                    for (index, sequence) in sequences.enumerated() {
                        let began = sequence.events.first { $0.kind == "pan_began" }
                        let distance = distances.indices.contains(index) ? distances[index] : nil
                        if began != nil, let distance, least == nil { least = distance }
                        drags.append(
                            "{ asked_pt = \(distance.map { number($0) } ?? absent), pan_began = \(began != nil), "
                                + "translation = \(began.map { quoted($0.detail) } ?? absent) }")
                    }
                    read.set("drags", "[\(drags.joined(separator: ", "))]")
                    read.set("least_asked_distance_that_began_pt", least.map { number($0) } ?? absent)
                },
                drive: { c in
                    guard let target = c.named["control"] else { return nil }
                    let frame = target.convert(target.bounds, to: nil)
                    let y = number(frame.midY)
                    return distances.map {
                        "pressdrag \(number(frame.midX)) \(y) \(number(frame.midX + $0)) \(y) 0.1"
                    }.joined(separator: "; sleep 1; ")
                }))
        list.append(
            timingScene(
                "stepper_hold",
                make: { c, backdrop in
                    let stepper = UIStepper()
                    stepper.maximumValue = 100
                    stepper.addTarget(notes, action: #selector(EventNotes.valueChanged(_:)), for: .valueChanged)
                    backdrop.addSubview(stepper)
                    stepper.sizeToFit()
                    stepper.center = CGPoint(x: backdrop.bounds.midX, y: backdrop.bounds.midY)
                    c.named["control"] = stepper
                    c.kept.append(notes)
                },
                derive: { c, read in
                    let changes = EventLog.shared.entries.filter { $0.kind == "value_changed" }.map { $0.time }
                    let began = c.touchSequences().first?.began
                    read.set("changes_after_touch_s", "[\(changes.map { precise($0 - (began ?? 0)) }.joined(separator: ", "))]")
                    read.set("touch_began_uptime_s", began.map(precise) ?? absent)
                    let intervals = zip(changes.dropFirst(), changes).map { precise($0 - $1) }
                    read.set("intervals_s", "[\(intervals.joined(separator: ", "))]")
                },
                drive: { c in
                    guard let stepper = c.named["control"] else { return nil }
                    let frame = stepper.convert(stepper.bounds, to: nil)
                    return "press \(number(frame.minX + frame.width * 3 / 4)) \(number(frame.midY)) 4.0"
                }))
        list.append(
            timingScene(
                "row_reveal",
                make: { c, backdrop in
                    let table = UITableView(frame: CGRect(x: 0, y: 20, width: backdrop.bounds.width, height: 300), style: .plain)
                    let rows = CountedRows(count: 30)
                    table.register(UITableViewCell.self, forCellReuseIdentifier: "row")
                    table.dataSource = rows
                    table.rowHeight = 44
                    backdrop.addSubview(table)
                    c.named["table"] = table
                    c.kept.append(rows)
                    EventLog.shared.observer = { [weak c, weak table] entry in
                        guard let c, let table, entry.kind == "touch", entry.phase == "began", c.notes["reveal"] == nil
                        else { return }
                        c.notes["reveal"] = "[]"
                        c.sampleEvery(0.016, for: 1, key: "reveal") { "offset_y_pt = \(number(table.contentOffset.y))" }
                    }
                },
                derive: { c, read in
                    EventLog.shared.observer = nil
                    read.set("reveal", c.notes["reveal"] ?? absent)
                    if let table = c.named["table"] as? UITableView {
                        read.set("selected", table.indexPathForSelectedRow.map { "\($0.row)" } ?? absent)
                        read.set("table_frame_pt", c.frameValue(table))
                    }
                },
                drive: { c in
                    // Row 6 spans 264 to 308 pt of the 300 pt table: its visible part tapped.
                    guard let table = c.named["table"] else { return nil }
                    let frame = table.convert(table.bounds, to: nil)
                    return "tap \(number(frame.midX)) \(number(frame.minY + 282))"
                }))
        reads.append(
            "[[timing]]\ncase = \"key_repeat\"\nstate = \(absent)\nreason = \"no UIKit API gives it, and XCUI cannot hold a key\"\n")
        return list
    }

    // MARK: P-8 calendar

    func calendarScenes() -> [MeasureScene] {
        var list: [MeasureScene] = []
        for appearance in appearances {
            for (part, fill) in [("fixed", "black"), ("fixed", "white"), ("today", "system")] {
                list.append(
                    MeasureScene(
                        name: "calendar", part: part, backdrop: fill, appearance: appearance, settle: 2, settles: true,
                        setup: { c in
                            let backdrop = c.cell(x: margin, y: c.stageTop, width: c.stageWidth, height: 420, fill: fill)
                            let picker = UIDatePicker()
                            picker.datePickerMode = .date
                            picker.preferredDatePickerStyle = .inline
                            if part == "fixed", let date = inlineDate {
                                picker.date = date
                                picker.minimumDate = Calendar(identifier: .gregorian).date(byAdding: .day, value: -5, to: date)
                            }
                            picker.frame = backdrop.bounds.insetBy(dx: barInset, dy: barInset)
                            backdrop.addSubview(picker)
                            c.named["picker"] = picker
                            return [
                                MeasureRegion(name: "picker", backdrop: fill, rect: { [weak backdrop] in
                                    guard let backdrop else { return .zero }
                                    return backdrop.convert(backdrop.bounds, to: nil)
                                })
                            ]
                        },
                        read: { c, read in c.calendarRead(read, part: part, fill: fill) }, teardown: nil))
            }
        }
        return list
    }

    func calendarRead(_ read: SceneRead, part: String, fill: String) {
        read.set("record", quoted("calendar"))
        guard let picker = named["picker"] as? UIDatePicker else { return }
        let scale = screenScale
        read.set("date", quoted(String(describing: picker.date)))
        read.set("minimum_date", picker.minimumDate.map { quoted(String(describing: $0)) } ?? absent)
        var labels: [String] = []
        var selected: UILabel?
        let day = part == "fixed" ? "15" : inlineDay()
        func visit(_ shown: UIView) {
            if let label = shown as? UILabel, let text = label.text {
                let frame = label.convert(label.bounds, to: nil)
                labels.append(
                    "{ text = \(quoted(text)), frame_pt = \(rectangle(frame)), "
                        + "frame_px = \(rectangle(CGRect(x: frame.minX * scale, y: frame.minY * scale, width: frame.width * scale, height: frame.height * scale))), "
                        + "font = \(fontValue(label.font)), color = \(hexOf(label.textColor, label.traitCollection)), "
                        + "enabled = \(label.isEnabled), hidden = \(label.isHidden) }")
                if text == day && selected == nil && !label.isHidden { selected = label }
            }
            shown.subviews.forEach(visit)
        }
        visit(picker)
        read.set("labels", "[\(labels.joined(separator: ", "))]")
        read.views += tree(picker, label: "picker", limit: 500, depth: 28)
        guard let selected else {
            read.set("selected", absent)
            return
        }
        let frame = selected.convert(selected.bounds, to: nil)
        let centre = CGPoint(x: frame.midX, y: frame.midY)
        read.set("selected_label_frame_pt", rectangle(frame))
        // The circle: the smallest square view (within 2 pt) of 24 to 64 pt holding the label's centre.
        var circle: UIView?
        func search(_ shown: UIView) {
            let box = shown.convert(shown.bounds, to: nil)
            if box.contains(centre) && abs(box.width - box.height) <= 2 && box.width >= 24 && box.width <= 64
                && (circle.map { box.width < $0.bounds.width } ?? true) && shown !== selected
            {
                circle = shown
            }
            shown.subviews.forEach(search)
        }
        search(picker)
        if let circle {
            let box = circle.convert(circle.bounds, to: nil)
            read.set("selected_circle_class", quoted(String(describing: type(of: circle))))
            read.set("selected_circle_frame_pt", rectangle(box))
            read.set("selected_circle_background", colorValue(circle.backgroundColor, circle.traitCollection))
            read.set("selected_circle_layer_background", colorValue(circle.layer.backgroundColor))
            read.set("selected_circle_corner_radius_pt", number(circle.layer.cornerRadius))
            let radius = box.width / 2
            pixel("calendar", "selected_centre", fill, at: CGPoint(x: box.midX, y: box.midY))
            pixel("calendar", "selected_edge", fill, at: CGPoint(x: box.midX + radius - 1 / (2 * scale), y: box.midY),
                  detail: "the circle's radius less half a pixel right of its centre")
        } else {
            read.set("selected_circle_frame_pt", absent)
            pixel("calendar", "selected_centre", fill, at: centre, detail: "the selected day's label's centre")
        }
    }

    /// Today's day of the month.
    func inlineDay() -> String { "\(Calendar(identifier: .gregorian).component(.day, from: Date()))" }

    // MARK: P-9 metrics

    func readMetrics() {
        let strings = ["a", "Button", "Il1", "WWW", "Hello world", "Supercalifragilistic"]
        let styles: [(String, UIFont.TextStyle)] = [
            ("footnote", .footnote), ("subheadline", .subheadline), ("body", .body), ("title3", .title3),
        ]
        let scale = screenScale
        func both(_ size: CGSize) -> String {
            "{ pt = \(pair(size)), px = \(pair(CGSize(width: size.width * scale, height: size.height * scale))) }"
        }
        let holder = UIView(frame: CGRect(x: 0, y: 200, width: view.bounds.width, height: 300))
        holder.alpha = 0
        view.addSubview(holder)
        for (styleName, style) in styles {
            let font = UIFont.preferredFont(forTextStyle: style)
            for string in strings {
                let attributes: [NSAttributedString.Key: Any] = [.font: font]
                let measured = (string as NSString).size(withAttributes: attributes)
                let bounding = (string as NSString).boundingRect(
                    with: CGSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude),
                    options: .usesLineFragmentOrigin, attributes: attributes, context: nil)
                let label = UILabel()
                label.font = font
                label.text = string
                var configuration = UIButton.Configuration.gray()
                configuration.title = string
                configuration.titleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { incoming in
                    var outgoing = incoming
                    outgoing.font = font
                    return outgoing
                }
                let button = UIButton(configuration: configuration)
                let segment = UISegmentedControl(items: [string])
                segment.setTitleTextAttributes([.font: font], for: .normal)
                for shown in [label, button, segment] as [UIView] { holder.addSubview(shown) }
                button.frame = CGRect(origin: .zero, size: button.intrinsicContentSize)
                segment.frame = CGRect(origin: CGPoint(x: 0, y: 100), size: segment.intrinsicContentSize)
                holder.layoutIfNeeded()
                reads.append(
                    """
                    [[metrics]]
                    string = \(quoted(string))
                    style = \(quoted(styleName))
                    font = \(fontValue(font))
                    size_with_attributes = \(both(measured))
                    bounding = \(both(bounding.size))
                    label_intrinsic = \(both(label.intrinsicContentSize))
                    label_size_that_fits = \(both(label.sizeThatFits(CGSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude))))
                    button_intrinsic = \(both(button.intrinsicContentSize))
                    button_title_frame = \(button.titleLabel.map { rectangle($0.frame) } ?? absent)
                    segment_intrinsic = \(both(segment.intrinsicContentSize))
                    segment_width = \(both(CGSize(width: segment.frame.width, height: segment.frame.height)))

                    """)
                for shown in [label, button, segment] as [UIView] { shown.removeFromSuperview() }
            }
        }
        holder.removeFromSuperview()
        let system = UIFont.systemFont(ofSize: 17) as CTFont
        for language in ["en", "ja", "zh-Hans", "zh-Hant", "ko", "ar", "he", "hi", "th"] {
            let list = CTFontCopyDefaultCascadeListForLanguages(system, [language] as CFArray)
            var families: [String] = []
            if let list {
                let array = list as NSArray
                for index in 0..<array.count {
                    let element = array.object(at: index)
                    if let descriptor = element as? UIFontDescriptor {
                        families.append(
                            quoted((descriptor.object(forKey: .family) as? String)
                                ?? (descriptor.object(forKey: .name) as? String) ?? "unnamed"))
                    } else {
                        families.append(described(element))
                    }
                }
            }
            reads.append(
                """
                [[metrics_cascade]]
                font = \(quoted(CTFontCopyPostScriptName(system) as String))
                size_pt = 17
                language = \(quoted(language))
                exists = \(list != nil)
                families = [\(families.joined(separator: ", "))]

                """)
        }
        for (styleName, style) in textStyles {
            let metrics = UIFontMetrics(forTextStyle: style)
            let base = UIFont.preferredFont(
                forTextStyle: style, compatibleWith: UITraitCollection(preferredContentSizeCategory: .large))
            let sizes = categories.map { name, category -> String in
                let scaled = metrics.scaledFont(
                    for: base, compatibleWith: UITraitCollection(preferredContentSizeCategory: category))
                return "{ category = \(quoted(name)), point_size = \(precise(Double(scaled.pointSize))) }"
            }
            reads.append(
                """
                [[metrics_scaled_font]]
                style = \(quoted(styleName))
                base_point_size = \(precise(Double(base.pointSize)))
                scaled = [\(sizes.joined(separator: ", "))]

                """)
        }
    }

    // MARK: P-10 raster

    func rasterScenes() -> [MeasureScene] {
        [
            MeasureScene(
                name: "raster", part: "shapes", backdrop: "grid", appearance: appearances[0], settle: 1.5, settles: true,
                setup: { c in
                    var regions: [MeasureRegion] = []
                    let width = ((c.stageWidth - gap) / 2).rounded(.down)
                    for (index, fill) in ["black", "white"].enumerated() {
                        let backdrop = c.cell(
                            x: margin + CGFloat(index) * (width + gap), y: c.stageTop, width: width, height: 340, fill: fill)
                        c.rasterShapes(in: backdrop, fill: fill)
                        regions.append(
                            MeasureRegion(name: "shapes", backdrop: fill, rect: { [weak backdrop] in
                                guard let backdrop else { return .zero }
                                return backdrop.convert(backdrop.bounds, to: nil)
                            }))
                    }
                    return regions
                },
                read: { c, read in
                    read.set("record", quoted("raster"))
                    read.set("scale", number(c.screenScale))
                    for fill in ["black", "white"] {
                        for (name, frame) in c.rasterBoxes[fill] ?? [] {
                            let px = 2 / c.screenScale
                            c.pixelBox("raster", name, fill, frame.insetBy(dx: -px, dy: -px), mode: "all",
                                       detail: "frame_pt \(rectangle(frame))")
                        }
                    }
                }, teardown: nil)
        ]
    }

    /// Black shapes at fractional offsets k/6 pt (k = 0 to 5), each 20 pt
    /// from the last: 1 pt wide views 20 tall; 10 x 10 views with a border of
    /// a pixel, 0.5 and 1 pt; 0.333 pt high separators; 1 pt lines stroked by
    /// a CAShapeLayer; a 10 x 10 rectangle of radius 3 at 1/6 pt.
    func rasterShapes(in backdrop: UIView, fill: String) {
        var boxes: [(String, CGRect)] = []
        let black = UIColor(red: 0, green: 0, blue: 0, alpha: 1)
        func add(_ name: String, _ frame: CGRect, _ make: () -> UIView) {
            let shown = make()
            shown.frame = frame
            backdrop.addSubview(shown)
            boxes.append((name, backdrop.convert(frame, to: nil)))
        }
        let borders: [(String, CGFloat)] = [("pixel", 1 / screenScale), ("half", 0.5), ("one", 1)]
        for k in 0..<6 {
            let offset = CGFloat(k) / 6
            let x = 10 + CGFloat(k) * 20 + offset
            add("fill_k\(k)", CGRect(x: x, y: 10, width: 1, height: 20)) {
                let shown = UIView()
                shown.backgroundColor = black
                return shown
            }
            for (row, (borderName, border)) in borders.enumerated() {
                add("border_\(borderName)_k\(k)", CGRect(x: x, y: 50 + CGFloat(row) * 30, width: 10, height: 10)) {
                    let shown = UIView()
                    shown.layer.borderWidth = border
                    shown.layer.borderColor = black.cgColor
                    return shown
                }
            }
            add("separator_k\(k)", CGRect(x: 10, y: 150 + CGFloat(k) * 10 + offset, width: 100, height: 0.333)) {
                let shown = UIView()
                shown.backgroundColor = black
                return shown
            }
            let lineY = 230 + CGFloat(k) * 10 + offset
            let line = CAShapeLayer()
            let path = UIBezierPath()
            path.move(to: CGPoint(x: 10, y: lineY))
            path.addLine(to: CGPoint(x: 110, y: lineY))
            line.path = path.cgPath
            line.strokeColor = black.cgColor
            line.fillColor = nil
            line.lineWidth = 1
            backdrop.layer.addSublayer(line)
            boxes.append(("line_k\(k)", backdrop.convert(CGRect(x: 10, y: lineY - 0.5, width: 100, height: 1), to: nil)))
        }
        let rect = CGRect(x: 10 + 1.0 / 6, y: 310 + 1.0 / 6, width: 10, height: 10)
        let rounded = CAShapeLayer()
        rounded.path = UIBezierPath(roundedRect: rect, cornerRadius: 3).cgPath
        rounded.fillColor = black.cgColor
        backdrop.layer.addSublayer(rounded)
        boxes.append(("rounded_rect", backdrop.convert(rect, to: nil)))
        rasterBoxes[fill] = boxes
    }

    // MARK: P-11 bars

    /// A point of a bar farthest from its labels and images, at its middle
    /// height (the bar's own material).
    func emptyPoint(in bar: UIView) -> CGPoint? {
        var occupied: [CGRect] = []
        func visit(_ shown: UIView) {
            if (shown is UILabel || shown is UIImageView) && !shown.isHidden {
                occupied.append(shown.convert(shown.bounds, to: nil))
            }
            shown.subviews.forEach(visit)
        }
        visit(bar)
        let frame = bar.convert(bar.bounds, to: nil)
        var best: (CGFloat, CGFloat)?
        var x = frame.minX + 8
        while x < frame.maxX - 8 {
            let distance = occupied.map { box -> CGFloat in max(box.minX - x, x - box.maxX, 0) }.min() ?? frame.width
            if best.map({ distance > $0.1 }) ?? true { best = (x, distance) }
            x += 4
        }
        return best.map { CGPoint(x: $0.0, y: frame.midY) }
    }

    func barScenes() -> [MeasureScene] {
        let rows = ["toolbar", "tab_bar_badge", "nav_back"]
        return appearances.map { appearance in
            MeasureScene(
                name: "bar", part: "bars", backdrop: "grid", appearance: appearance, settle: settleSeconds, settles: true,
                setup: { c in
                    let made = moreSpecimens()
                    var samplesKept: [Sample] = []
                    let regions = c.grid(rows: rows, height: 64, spans: true) { row, _ in
                        guard let specimen = made.first(where: { $0.name == row }) else { return UIView() }
                        let sample = specimen.make(.medium)
                        samplesKept.append(sample)
                        return sample.view
                    }
                    c.kept += samplesKept as [AnyObject]
                    return regions
                },
                read: { c, read in
                    read.set("record", quoted("bar"))
                    for row in rows {
                        guard let bar = c.named["\(row)/system"] else { continue }
                        read.set("\(row)_frame_pt", c.frameValue(bar))
                        read.views += c.tree(bar, label: row, limit: 160, depth: 18)
                        var badges: [String] = []
                        func visit(_ shown: UIView) {
                            if String(describing: type(of: shown)).contains("Badge") {
                                badges.append(
                                    "{ class = \(quoted(String(describing: type(of: shown)))), frame_pt = \(c.frameValue(shown)), "
                                        + "corner_radius_pt = \(number(shown.layer.cornerRadius)), "
                                        + "background = \(colorValue(shown.backgroundColor, shown.traitCollection)) }")
                            }
                            shown.subviews.forEach(visit)
                        }
                        visit(bar)
                        read.set("\(row)_badges", "[\(badges.joined(separator: ", "))]")
                        for fill in ["black", "white"] {
                            guard let shown = c.named["\(row)/\(fill)"] else { continue }
                            func labels(_ view: UIView) {
                                if let label = view as? UILabel, let text = label.text, !text.isEmpty, !label.isHidden {
                                    c.pixelBox("bar", "\(row)_label_\(text)", fill, label.convert(label.bounds, to: nil), mode: "darkest")
                                }
                                view.subviews.forEach(labels)
                            }
                            labels(shown)
                            if let point = c.emptyPoint(in: shown) { c.pixel("bar", "\(row)_empty", fill, at: point) }
                        }
                    }
                }, teardown: nil)
        }
    }

    // MARK: P-12 split

    func splitStage() -> [MeasureRegion] {
        var configuration = UICollectionLayoutListConfiguration(appearance: .sidebar)
        configuration.headerMode = .supplementary
        let collection = UICollectionView(
            frame: .zero, collectionViewLayout: UICollectionViewCompositionalLayout.list(using: configuration))
        let rows: [(String, [(String, String)])] = [
            ("Places", [("Home", "house"), ("Documents", "doc"), ("Downloads", "arrow.down.circle")]),
            ("Tags", [("Red", "tag"), ("Blue", "tag")]),
        ]
        let registration = UICollectionView.CellRegistration<UICollectionViewListCell, String> { cell, _, item in
            var content = cell.defaultContentConfiguration()
            content.text = item
            let symbol = rows.flatMap { $0.1 }.first { $0.0 == item }?.1
            content.image = symbol.flatMap { UIImage(systemName: $0) }
            cell.contentConfiguration = content
        }
        let header = UICollectionView.SupplementaryRegistration<UICollectionViewListCell>(
            elementKind: UICollectionView.elementKindSectionHeader
        ) { view, _, indexPath in
            var content = view.defaultContentConfiguration()
            content.text = rows.indices.contains(indexPath.section) ? rows[indexPath.section].0 : nil
            view.contentConfiguration = content
        }
        let source = UICollectionViewDiffableDataSource<Int, String>(collectionView: collection) { view, indexPath, item in
            view.dequeueConfiguredReusableCell(using: registration, for: indexPath, item: item)
        }
        source.supplementaryViewProvider = { view, _, indexPath in
            view.dequeueConfiguredReusableSupplementary(using: header, for: indexPath)
        }
        var snapshot = NSDiffableDataSourceSnapshot<Int, String>()
        snapshot.appendSections([0, 1])
        for (index, section) in rows.enumerated() { snapshot.appendItems(section.1.map { $0.0 }, toSection: index) }
        source.apply(snapshot, animatingDifferences: false)
        let primary = UIViewController()
        collection.frame = primary.view.bounds
        collection.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        primary.view.addSubview(collection)
        let secondary = UIViewController()
        secondary.view.backgroundColor = .systemBackground
        let split = UISplitViewController(style: .doubleColumn)
        split.preferredDisplayMode = .oneBesideSecondary
        split.setViewController(primary, for: .primary)
        split.setViewController(secondary, for: .secondary)
        addChild(split)
        split.view.frame = view.bounds
        split.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(split.view)
        split.didMove(toParent: self)
        kept.append(split)
        kept.append(source)
        named["split"] = split.view
        named["sidebar"] = collection
        split.view.layoutIfNeeded()
        collection.selectItem(at: IndexPath(item: 1, section: 0), animated: false, scrollPosition: [])
        return [wholeRegion("split", "system")]
    }

    func splitRemove() {
        for child in children {
            child.willMove(toParent: nil)
            child.view.removeFromSuperview()
            child.removeFromParent()
        }
    }

    func sidebarState() -> String {
        guard let collection = named["sidebar"] as? UICollectionView else { return "sidebar = \(absent)" }
        let selected = (collection.indexPathsForSelectedItems ?? []).map { "[\($0.section), \($0.item)]" }.sorted()
        let focused = UIFocusSystem.focusSystem(for: self)?.focusedItem.map { quoted(String(describing: type(of: $0))) } ?? absent
        let cells = collection.visibleCells.compactMap { $0 as? UICollectionViewListCell }
            .sorted { $0.frame.minY < $1.frame.minY }.map { cell -> String in
                let text = (cell.contentConfiguration as? UIListContentConfiguration)?.text ?? ""
                return "{ text = \(quoted(text)), state = \(described(cell.configurationState)), focused = \(cell.isFocused), "
                    + "background = \(cell.backgroundConfiguration.map { hexOf($0.updated(for: cell.configurationState).resolvedBackgroundColor(for: cell.tintColor), cell.traitCollection) } ?? absent) }"
            }
        return "selected = [\(selected.joined(separator: ", "))], focused_item = \(focused), cells = [\(cells.joined(separator: ", "))]"
    }

    func splitRead(_ read: SceneRead, state: String) {
        read.set("record", quoted("split"))
        read.set("state", quoted(state))
        read.set("interface_orientation", "\(view.window?.windowScene?.interfaceOrientation.rawValue ?? -1)")
        read.set("view_bounds_pt", rectangle(view.bounds))
        guard let splitView = named["split"], let split = children.first as? UISplitViewController,
            let collection = named["sidebar"] as? UICollectionView
        else { return }
        read.set("primary_column_width_pt", number(split.primaryColumnWidth))
        read.set("display_mode", "\(split.displayMode.rawValue)")
        read.set("is_collapsed", "\(split.isCollapsed)")
        read.set("primary_frame_pt", frameValue(split.viewController(for: .primary)?.view))
        read.set("sidebar_background", colorValue(collection.backgroundColor, collection.traitCollection))
        read.set("sidebar_background_view", collection.backgroundView.map { quoted(String(describing: type(of: $0))) } ?? absent)
        read.set("sidebar_state", "{ \(sidebarState()) }")
        read.views += tree(splitView, label: "split", limit: 400, depth: 26)
        guard state != "landscape" else { return }
        let lastBottom = collection.visibleCells.map { $0.convert($0.bounds, to: nil).maxY }.max() ?? 0
        let sidebarFrame = collection.convert(collection.bounds, to: nil)
        pixel("split", "sidebar_empty", "system", at: CGPoint(x: sidebarFrame.midX, y: lastBottom + 60))
        var divider: UIView?
        func visit(_ shown: UIView) {
            let frame = shown.convert(shown.bounds, to: nil)
            if divider == nil && frame.width > 0 && frame.width <= 2 && frame.height >= 300 { divider = shown }
            shown.subviews.forEach(visit)
        }
        visit(splitView)
        if let divider {
            let frame = divider.convert(divider.bounds, to: nil)
            read.set("divider_class", quoted(String(describing: type(of: divider))))
            read.set("divider_frame_pt", rectangle(frame))
            read.set("divider_background", colorValue(divider.backgroundColor, divider.traitCollection))
            let px = 1 / screenScale
            pixelBox(
                "split", "divider_across", "system",
                CGRect(x: frame.minX - 3 * px, y: frame.midY, width: frame.width + 6 * px, height: px), mode: "all")
        } else {
            read.set("divider_frame_pt", absent)
            pixel("split", "column_edge", "system", at: CGPoint(x: sidebarFrame.maxX, y: sidebarFrame.midY))
        }
    }

    func splitScenes() -> [MeasureScene] {
        guard isPad else {
            reads.append("[[split]]\nstate = \(absent)\nreason = \"the iPad's (spec P-12)\"\n\n")
            return []
        }
        var list: [MeasureScene] = []
        for appearance in appearances {
            list.append(
                MeasureScene(
                    name: "split", part: "portrait", backdrop: "system", appearance: appearance, settle: settleSeconds,
                    settles: true, setup: { c in c.splitStage() },
                    read: { c, read in c.splitRead(read, state: "portrait") },
                    teardown: { c, done in
                        c.splitRemove()
                        done()
                    }))
        }
        let light = appearances[0]
        list.append(
            MeasureScene(
                name: "split", part: "inactive", backdrop: "system", appearance: light, settle: settleSeconds, settles: true,
                setup: { c in
                    let regions = c.splitStage()
                    c.named["split"]?.traitOverrides.activeAppearance = .inactive
                    return regions
                },
                read: { c, read in c.splitRead(read, state: "inactive") },
                teardown: { c, done in
                    c.splitRemove()
                    done()
                }))
        list.append(
            MeasureScene(
                name: "split", part: "hover", backdrop: "system", appearance: light, settle: 0.2, settles: false,
                setup: { c in
                    let regions = c.splitStage()
                    if let collection = c.named["sidebar"] {
                        let notes = EventNotes()
                        collection.addGestureRecognizer(
                            UIHoverGestureRecognizer(target: notes, action: #selector(EventNotes.hover(_:))))
                        c.kept.append(notes)
                    }
                    c.sampleEvery(0.25, for: 40, key: "split_hover") { c.sidebarState() }
                    return regions
                },
                read: { c, read in
                    c.splitRead(read, state: "hover")
                    read.set("hover_samples", c.notes["split_hover"] ?? absent)
                },
                teardown: { c, done in
                    c.splitRemove()
                    done()
                },
                drive: { c in
                    guard let collection = c.named["sidebar"] as? UICollectionView,
                        let cell = collection.cellForItem(at: IndexPath(item: 2, section: 0))
                    else { return nil }
                    return c.centre(cell).map { "hover \($0.x) \($0.y)" }
                }))
        list.append(
            MeasureScene(
                name: "split", part: "keys", backdrop: "system", appearance: light, settle: 0.5, settles: true,
                setup: { c in
                    let regions = c.splitStage()
                    c.sampleEvery(0.25, for: 40, key: "split_keys") { c.sidebarState() }
                    return regions
                },
                read: { c, read in
                    c.splitRead(read, state: "keys")
                    read.set("key_samples", c.notes["split_keys"] ?? absent)
                },
                teardown: { c, done in
                    c.splitRemove()
                    done()
                },
                drive: { _ in
                    "key tab; sleep 1; key down; sleep 1; key up; sleep 1; key space; sleep 1; key return; sleep 1; key tab"
                }))
        list.append(
            MeasureScene(
                name: "split", part: "landscape", backdrop: "system", appearance: light, settle: 3, settles: false,
                setup: { c in
                    let regions = c.splitStage()
                    c.rotate(.landscapeRight)
                    return regions
                },
                read: { c, read in
                    c.splitRead(read, state: "landscape")
                    read.set("rotation", c.notes["rotation"] ?? quoted("requested"))
                },
                teardown: { c, done in
                    c.splitRemove()
                    c.rotate(.portrait)
                    DispatchQueue.main.asyncAfter(deadline: .now() + 3) { done() }
                }, checksCode: false))
        return list
    }

    /// Asks the window scene for an orientation; a refusal goes to
    /// notes["rotation"].
    func rotate(_ orientations: UIInterfaceOrientationMask) {
        guard let windowScene = view.window?.windowScene else {
            notes["rotation"] = quoted("no window scene")
            return
        }
        windowScene.requestGeometryUpdate(.iOS(interfaceOrientations: orientations)) { [weak self] error in
            DispatchQueue.main.async { self?.notes["rotation"] = quoted("refused: \(error.localizedDescription)") }
        }
    }
}
