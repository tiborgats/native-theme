// The controls of macOS the Rust probe does not measure, shown by AppKit and
// read from its public properties and from pictures (the 0.8.4 run 2b). Built
// and run by os-probe.yml's appkit-host job, one process a case, so that a
// case that ends the process costs no other its numbers:
//
//     swiftc -parse-as-library -O -swift-version 5 tools/appkit-host/*.swift -o appkit-host
//     ./appkit-host --list
//     ./appkit-host <out-dir> <case>
//
// A case writes <out-dir>/<case>/probe.toml, the table
// [macos.appkit_host.<case>] with its `method` and its `errors`, and its
// pictures in <out-dir>/<case>/<appearance>/. The exit status is 0 where it
// has no error, 1 where it has one, 2 for a wrong call, 3 where the case did
// not end in 240 s.

import AppKit

@MainActor
struct Case {
    let name: String
    let work: @MainActor (Run) throws -> Void
}

@MainActor
func allCases() -> [Case] {
    [
        Case(name: "known_colors", work: knownColors),
        Case(name: "button_icon", work: buttonIcon),
        Case(name: "box_title", work: boxTitle),
        Case(name: "pop_up_room", work: popUpRoom),
        Case(name: "combo_arrow", work: comboArrow),
        Case(name: "placeholder", work: placeholder),
        Case(name: "segment_room", work: segmentRoom),
        Case(name: "token_room", work: tokenRoom),
        Case(name: "separator_ticks", work: separatorTicks),
        Case(name: "calendar_cells", work: calendarCells),
        Case(name: "list_end", work: listEnd),
        Case(name: "row_icon", work: rowIcon),
        Case(name: "header_sort", work: headerSort),
        Case(name: "source_group", work: sourceGroup),
        Case(name: "toolbar_room", work: toolbarRoom),
        Case(name: "expander", work: expander),
        Case(name: "color_names", work: colorNames),
        Case(name: "pointer", work: pointer),
        Case(name: "text_rendering", work: textRendering),
    ]
}

/// The system, the screen and the settings the case ran under.
@MainActor
func environmentTable() -> Table {
    let t = Table()
    let workspace = NSWorkspace.shared
    t["os"] = .text(ProcessInfo.processInfo.operatingSystemVersionString)
    if let screen = NSScreen.screens.first {
        t["screen_frame_pt_xywh"] = rectValue(screen.frame)
        t["screen_scale"] = num(screen.backingScaleFactor)
        t["screen_color_space"] = .text(screen.colorSpace?.localizedName ?? "unavailable: none")
    }
    t["reduce_transparency"] = .flag(workspace.accessibilityDisplayShouldReduceTransparency)
    t["increase_contrast"] = .flag(workspace.accessibilityDisplayShouldIncreaseContrast)
    t["reduce_motion"] = .flag(workspace.accessibilityDisplayShouldReduceMotion)
    t["isFullKeyboardAccessEnabled"] = .flag(NSApp.isFullKeyboardAccessEnabled)
    for key in ["AppleAccentColor", "AppleHighlightColor", "AppleInterfaceStyle", "AppleKeyboardUIMode", "AppleShowScrollBars"] {
        if let value = UserDefaults.standard.object(forKey: key) {
            t[key] = .text("\(value)")
        } else {
            t[key] = .unavailable("not set")
        }
    }
    return t
}

@main
struct AppKitHost {
    @MainActor
    static func main() {
        let arguments = CommandLine.arguments
        if arguments.count == 2, arguments[1] == "--list" {
            for entry in allCases() { print(entry.name) }
            exit(0)
        }
        guard arguments.count == 3, let chosen = allCases().first(where: { $0.name == arguments[2] }) else {
            print("usage: appkit-host --list | appkit-host <out-dir> <case>")
            exit(2)
        }
        let folder = "\(arguments[1])/\(chosen.name)"
        do {
            try FileManager.default.createDirectory(atPath: folder, withIntermediateDirectories: true)
        } catch {
            print("error: \(chosen.name): \(error)")
            exit(1)
        }
        let name = chosen.name
        Thread.detachNewThread {
            Thread.sleep(forTimeInterval: 240)
            print("error: \(name): not ended after 240 s")
            fflush(nil)
            _exit(3)
        }
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        app.finishLaunching()
        app.activate(ignoringOtherApps: true)
        pump(3, until: { NSApp.isActive })
        // The pointer off every window, at the screen's left side.
        if let high = NSScreen.screens.first?.frame.height { postMouse(.mouseMoved, CGPoint(x: 1, y: high / 2)) }
        let run = Run(name: chosen.name, folder: folder)
        run.table["environment"] = .table(environmentTable())
        run.save()
        let begun = Date()
        run.attempt("the case") { try chosen.work(run) }
        run.table["seconds"] = .number(Date().timeIntervalSince(begun))
        run.save()
        print("\(chosen.name): \(run.errors.count) errors, \(Int(Date().timeIntervalSince(begun))) s")
        fflush(nil)
        exit(run.errors.isEmpty ? 0 : 1)
    }
}
