// The window the cases put their controls in, and how it is read: as the Rust
// probe's button pass does, offscreen (cacheDisplay) at 1 and 2 pixels a point
// and off the screen (`screencapture -x -o -l`) over the window's own
// background, a black and a white backdrop, the last two solved into the
// controls' own layer.

import AppKit

let appearances: [(key: String, name: NSAppearance.Name)] = [("aqua", .aqua), ("darkAqua", .darkAqua)]

let stageMethod: String = [
    "a titled window (empty title) of the application, made key with makeKeyAndOrderFront:, no first responder unless the case says otherwise, its content a flipped view; ",
    "per appearance (aqua, darkAqua: the window's appearance set, then 0.5 s) and state four sources: ",
    "render_1x and render_2x, the content view drawn with cacheDisplayInRect:toBitmapImageRep: into 8-bit RGBA bitmaps of 1 and 2 pixels a point over transparency (<state>-render-1x.png, -2x.png); ",
    "window_1x, the window's `screencapture -x -o -l` at the screen's scale, cropped to the content (<state>.png holds the whole window); ",
    "layer_1x, the controls' own layer solved from two more captures with the content view's ground filled sRGB 0,0,0 and 255,255,255 (<state>-over-black.png, -over-white.png), its largest difference between two channels' alphas in bytes as layer_spread (a glass that answers its ground gives a large one, and its layer is then no layer). ",
    "Bytes are the bitmaps' own, as #rrggbbaa with straight alpha; lengths are points, rectangles x, y, width, height from the top left. ",
    "ink is what differs from the ground named, by more than an eighth of the largest difference (and 5 bytes); box_pt_xywh its whole pixels; sides_pt_ltrb its sides with an outermost row or column counted by its strongest pixel's share; strongest its pixel farthest from the ground; area_pt2 the sum of the pixels' shares",
].joined()

/// One case's table, its folder and its errors.
@MainActor
final class Run {
    let name: String
    let folder: String
    let table = Table()
    /// What only weak references hold: delegates.
    var kept: [AnyObject] = []
    private(set) var errors: [String] = []

    init(name: String, folder: String) {
        self.name = name
        self.folder = folder
    }

    func fail(_ reason: String) {
        errors.append(reason)
        print("error: \(name): \(reason)")
        fflush(nil)
    }

    /// `work`, its failure an error of the case.
    func attempt(_ what: String, _ work: () throws -> Void) {
        do { try work() } catch { fail("\(what): \(error)") }
    }

    /// Writes probe.toml as the case stands.
    func save() {
        table["errors"] = .list(errors.map { Value.text($0) })
        do {
            try tomlText(table, path: ["macos", "appkit_host", name])
                .write(toFile: "\(folder)/probe.toml", atomically: true, encoding: .utf8)
        } catch {
            print("error: \(name): probe.toml: \(error)")
        }
    }
}

final class FlippedView: NSView {
    override var isFlipped: Bool { true }
}

/// An opaque ground under the controls, hidden but for the two backdrops.
final class GroundView: NSView {
    var color = NSColor.black { didSet { needsDisplay = true } }
    override func draw(_ dirtyRect: NSRect) {
        color.setFill()
        bounds.fill()
    }
}

/// Runs the application's events for `seconds`, or until `done`.
@MainActor
func pump(_ seconds: Double, until done: () -> Bool = { false }) {
    let end = Date(timeIntervalSinceNow: seconds)
    while Date() < end && !done() {
        if let event = NSApp.nextEvent(
            matching: .any, until: Date(timeIntervalSinceNow: 0.02), inMode: .default, dequeue: true)
        {
            NSApp.sendEvent(event)
        }
        NSApp.updateWindows()
    }
}

/// `screencapture` of one window, without its shadow.
func captureWindow(_ number: Int, to path: String) throws {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
    process.arguments = ["-x", "-o", "-l", String(number), path]
    try process.run()
    let limit = Date(timeIntervalSinceNow: 20)
    while process.isRunning {
        if Date() > limit {
            process.terminate()
            throw Failure("screencapture timed out after 20 s")
        }
        Thread.sleep(forTimeInterval: 0.01)
    }
    guard process.terminationStatus == 0 else { throw Failure("screencapture exited with \(process.terminationStatus)") }
    guard FileManager.default.fileExists(atPath: path) else { throw Failure("screencapture wrote no \(path)") }
}

func bitmap(atPath path: String) throws -> NSBitmapImageRep {
    guard let data = FileManager.default.contents(atPath: path), let rep = NSBitmapImageRep(data: data) else {
        throw Failure("cannot decode \(path)")
    }
    return rep
}

func writePNG(_ rep: NSBitmapImageRep, to path: String) throws {
    guard let data = rep.representation(using: .png, properties: [:]) else { throw Failure("no PNG for \(path)") }
    try data.write(to: URL(fileURLWithPath: path))
}

/// `view` within `rect` drawn offscreen, `scale` pixels a point.
@MainActor
func drawOffscreen(_ view: NSView, _ rect: CGRect, scale: Int, to path: String) throws -> Layer {
    let wide = Int((rect.width * CGFloat(scale)).rounded(.up))
    let high = Int((rect.height * CGFloat(scale)).rounded(.up))
    guard wide > 0, high > 0,
        let rep = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: wide, pixelsHigh: high, bitsPerSample: 8, samplesPerPixel: 4,
            hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)
    else { throw Failure("no bitmap of \(wide) x \(high) pixels") }
    rep.size = rect.size
    view.cacheDisplay(in: rect, to: rep)
    try writePNG(rep, to: path)
    return try Layer(rep: rep, scale: Double(scale))
}

struct Shot {
    let source: String
    let layer: Layer
}

@MainActor
final class Stage {
    let run: Run
    let window: NSWindow
    let content = FlippedView()
    let ground = GroundView()

    init(_ run: Run, width: CGFloat, height: CGFloat) {
        self.run = run
        window = NSWindow(
            contentRect: CGRect(x: 30, y: 60, width: width, height: height),
            styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        window.title = ""
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        content.frame = CGRect(x: 0, y: 0, width: width, height: height)
        ground.frame = content.bounds
        ground.autoresizingMask = [.width, .height]
        ground.isHidden = true
        content.addSubview(ground)
        window.contentView = content
    }

    /// Adds `view` with its top left at `x`, `y`, at its own size.
    func add(_ view: NSView, _ x: CGFloat, _ y: CGFloat) {
        view.setFrameOrigin(CGPoint(x: x, y: y))
        content.addSubview(view)
    }

    /// Shows the window and waits until it is key in the active application.
    func show() {
        makeKey(window, run)
        window.makeFirstResponder(nil)
        run.table["window_frame_pt_xywh"] = rectValue(window.frame)
        run.table["backing_scale"] = num(window.backingScaleFactor)
        run.table["is_key"] = .flag(window.isKeyWindow)
    }

    /// `rect` of `view` in the content view's points.
    func place(_ rect: CGRect, of view: NSView) -> CGRect { content.convert(rect, from: view) }

    func place(_ view: NSView) -> CGRect { place(view.bounds, of: view) }

    /// `work` in each appearance with a table of its own.
    func eachAppearance(_ work: (String, Table) throws -> Void) {
        for appearance in appearances {
            window.appearance = NSAppearance(named: appearance.name)
            window.displayIfNeeded()
            pump(0.5)
            run.attempt(appearance.key) { try work(appearance.key, run.table.sub(appearance.key)) }
            run.save()
        }
        window.orderOut(nil)
    }

    /// The window's capture to `<appearance>/<file>.png`, cropped to the
    /// content view.
    func capture(_ appearance: String, _ file: String) throws -> Layer {
        let path = try self.path(appearance, file)
        try captureWindow(window.windowNumber, to: path)
        return try contentLayer(path)
    }

    /// The window capture at `path`, cropped to the content view.
    func contentLayer(_ path: String) throws -> Layer {
        let rep = try bitmap(atPath: path)
        let scale = Double(rep.pixelsWide) / Double(window.frame.width)
        let whole = try Layer(rep: rep, scale: scale)
        let inWindow = content.convert(content.bounds, to: nil)
        return whole.cropped(
            whole.box(
                CGRect(
                    x: inWindow.minX, y: window.frame.height - inWindow.maxY, width: inWindow.width,
                    height: inWindow.height)))
    }

    func path(_ appearance: String, _ file: String) throws -> String {
        let folder = "\(run.folder)/\(appearance)"
        try FileManager.default.createDirectory(atPath: folder, withIntermediateDirectories: true)
        return "\(folder)/\(file).png"
    }

    /// The content over the two backdrops: its layer, and the backdrops'
    /// solution's spread. `take` captures, given the file's name.
    func solved(_ appearance: String, _ state: String, take: @MainActor (String) throws -> Layer) throws -> (layer: Layer, spread: Double) {
        defer {
            ground.isHidden = true
            window.displayIfNeeded()
        }
        func over(_ color: NSColor, _ name: String) throws -> Layer {
            ground.color = color
            ground.isHidden = false
            window.displayIfNeeded()
            pump(0.3)
            return try take("\(state)-over-\(name)")
        }
        let black = try over(NSColor(srgbRed: 0, green: 0, blue: 0, alpha: 1), "black")
        let white = try over(NSColor(srgbRed: 1, green: 1, blue: 1, alpha: 1), "white")
        return try Layer.solve(black: black, white: white, ground: (Int(3 * black.scale), black.height / 2))
    }

    /// The content in `state` by every source; a source that fails is an
    /// error and left out. `t` takes the key status and the layer's spread.
    func shoot(_ appearance: String, _ state: String, _ t: Table, scales: [Int] = [1, 2], solve: Bool = true) -> [Shot] {
        var shots: [Shot] = []
        window.displayIfNeeded()
        pump(0.3)
        for scale in scales {
            run.attempt("\(appearance) \(state) render \(scale)x") {
                let layer = try drawOffscreen(
                    content, content.bounds, scale: scale, to: path(appearance, "\(state)-render-\(scale)x"))
                shots.append(Shot(source: "render_\(scale)x", layer: layer))
            }
        }
        t["is_key"] = .flag(window.isKeyWindow)
        run.attempt("\(appearance) \(state) window") {
            shots.append(Shot(source: "window_1x", layer: try capture(appearance, state)))
        }
        if solve {
            run.attempt("\(appearance) \(state) layer") {
                let (layer, spread) = try solved(appearance, state) { try capture(appearance, $0) }
                t["layer_spread"] = .number(spread)
                shots.append(Shot(source: "layer_1x", layer: layer))
            }
        }
        if !window.isKeyWindow { run.fail("\(appearance) \(state): the window is not key") }
        return shots
    }

    /// The left button held at `point` of the content view while the window
    /// is captured to `path`, then released and Escape pressed. The button
    /// goes down and up from a second thread: a control tracks the pointer in
    /// a loop of its own on the main one. Nothing is posted where another
    /// window lies at the point.
    func captureHeld(at point: CGPoint, to path: String) throws {
        let screen = window.convertPoint(toScreen: content.convert(point, to: nil))
        let under = NSWindow.windowNumber(at: screen, belowWindowWithWindowNumber: 0)
        let number = window.windowNumber
        guard under == number else { throw Failure("window \(under), not the host's \(number), lies at the point: nothing posted") }
        guard let high = NSScreen.screens.first?.frame.height else { throw Failure("no screen") }
        let at = CGPoint(x: screen.x, y: high - screen.y)
        let press = Press()
        Thread.detachNewThread {
            var problem: String?
            postMouse(.mouseMoved, at)
            Thread.sleep(forTimeInterval: 0.3)
            postMouse(.leftMouseDown, at)
            Thread.sleep(forTimeInterval: 0.5)
            do { try captureWindow(number, to: path) } catch { problem = "\(error)" }
            postMouse(.leftMouseUp, at)
            Thread.sleep(forTimeInterval: 0.3)
            postEscape()
            Thread.sleep(forTimeInterval: 0.3)
            postMouse(.mouseMoved, CGPoint(x: 1, y: high / 2))
            Thread.sleep(forTimeInterval: 0.3)
            press.finish(problem)
        }
        pump(30, until: { press.isDone })
        guard press.isDone else { throw Failure("the press did not end within 30 s") }
        if let problem = press.problem { throw Failure(problem) }
    }
}

/// How a press on the second thread went.
final class Press: @unchecked Sendable {
    private let lock = NSLock()
    private var done = false
    private var reason: String?

    func finish(_ problem: String?) {
        lock.lock()
        done = true
        reason = problem
        lock.unlock()
    }

    var isDone: Bool {
        lock.lock()
        defer { lock.unlock() }
        return done
    }

    var problem: String? {
        lock.lock()
        defer { lock.unlock() }
        return reason
    }
}

func postMouse(_ type: CGEventType, _ at: CGPoint) {
    CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: at, mouseButton: .left)?
        .post(tap: .cghidEventTap)
}

/// Escape (virtual key 53) down and up.
func postEscape() {
    for down in [true, false] {
        CGEvent(keyboardEventSource: nil, virtualKey: 53, keyDown: down)?.post(tap: .cghidEventTap)
    }
}

/// Brings `window` to the front until it is key, at most 10 s.
@MainActor
func makeKey(_ window: NSWindow, _ run: Run) {
    NSApp.activate(ignoringOtherApps: true)
    window.makeKeyAndOrderFront(nil)
    for _ in 0..<50 where !(NSApp.isActive && window.isKeyWindow) {
        pump(0.2)
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
    }
    if !(NSApp.isActive && window.isKeyWindow) { run.fail("the window did not become key within 10 s") }
}
