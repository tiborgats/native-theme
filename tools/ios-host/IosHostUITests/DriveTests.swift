// The iOS host's driven measure passes (tools/ios-host/IosHost/
// MeasurePasses.swift): launches the app in measure mode with the run's name
// (IOS_HOST_RUN), `driven`, its passes and colours (IOS_HOST_PASSES,
// IOS_HOST_COLORS) and the settings' launch arguments (IOS_HOST_ARGS,
// space-separated), which run.sh passes as TEST_RUNNER_ variables; then
// performs each script the app posts as the label of the element `drive-1`,
// `drive-2`, … until the app shows `measure-done`. A script's steps are
// separated by `;`, coordinates in the window's points:
//
// - `tap x y`, `press x y seconds`, `hover x y` (iOS 15+, an iPad);
// - `drag x1 y1 x2 y2 press_seconds hold_seconds`: pressed, dragged, held;
// - `pressdrag x1 y1 x2 y2 press_seconds`: pressed and dragged, no hold;
// - `tappair x y gap_seconds`: two taps, the gap slept between them (XCUI's
//   own wait for the app adds to it: the app logs the touches' times);
// - `doubletap x y`: XCUI's double tap;
// - `key name [command]`: a key typed (down, up, left, right, return,
//   escape, tab, space, or one character), with Command where asked;
// - `sleep seconds`; `@hold seconds` (the app's, skipped here).

import XCTest

final class DriveTests: XCTestCase {
    let waitSeconds = 1800.0
    // PressTests' bound on a hover's tries.
    let hoverTries = 10

    func testDrive() throws {
        let environment = ProcessInfo.processInfo.environment
        let app = XCUIApplication()
        var arguments = [environment["IOS_HOST_RUN"] ?? "measure", "driven"]
        if let passes = environment["IOS_HOST_PASSES"], !passes.isEmpty { arguments.append("passes=\(passes)") }
        if let colors = environment["IOS_HOST_COLORS"], !colors.isEmpty { arguments.append("colors=\(colors)") }
        arguments += (environment["IOS_HOST_ARGS"] ?? "").split(separator: " ").map(String.init)
        app.launchArguments = arguments
        app.launch()
        let done = app.staticTexts["measure-done"]
        var number = 1
        while true {
            let marker = app.descendants(matching: .any).matching(identifier: "drive-\(number)").firstMatch
            let start = Date()
            var found = false
            while Date().timeIntervalSince(start) < waitSeconds {
                if marker.exists {
                    found = true
                    break
                }
                if done.exists || app.state == .notRunning { break }
                Thread.sleep(forTimeInterval: 0.2)
            }
            if !found {
                XCTAssertTrue(done.exists, "neither drive-\(number) nor measure-done within \(waitSeconds) s")
                if done.exists { XCTAssertEqual(done.label, "measure-done", "the app reported failures") }
                break
            }
            let script = marker.label
            perform(script, number: number, in: app)
            // The app takes the marker away once the drive is over.
            let posted = Date()
            while marker.exists && Date().timeIntervalSince(posted) < waitSeconds && app.state != .notRunning {
                Thread.sleep(forTimeInterval: 0.2)
            }
            number += 1
        }
        app.terminate()
    }

    func perform(_ script: String, number: Int, in app: XCUIApplication) {
        let origin = app.coordinate(withNormalizedOffset: CGVector(dx: 0, dy: 0))
        let appFrame = app.frame
        func at(_ x: Double, _ y: Double) -> XCUICoordinate {
            origin.withOffset(CGVector(dx: x - appFrame.minX, dy: y - appFrame.minY))
        }
        for step in script.split(separator: ";") {
            let words = step.split(separator: " ").map(String.init)
            guard let verb = words.first else { continue }
            let values = words.dropFirst().compactMap { Double($0) }
            switch (verb, values.count) {
            case ("tap", 2):
                at(values[0], values[1]).tap()
            case ("press", 3):
                at(values[0], values[1]).press(forDuration: values[2])
            case ("hover", 2):
                guard #available(iOS 15.0, *) else {
                    XCTFail("XCUICoordinate.hover() needs iOS 15")
                    continue
                }
                // As PressTests' hover: from the window's corner onto the
                // point, again while the drive lasts, as the pointer leaves
                // on its own; the app ends the drive once its input is quiet.
                let marker = app.descendants(matching: .any).matching(identifier: "drive-\(number)").firstMatch
                var tries = 0
                repeat {
                    origin.withOffset(CGVector(dx: 4, dy: 4)).hover()
                    at(values[0], values[1]).hover()
                    tries += 1
                    let tried = Date()
                    while marker.exists && Date().timeIntervalSince(tried) < 8 { Thread.sleep(forTimeInterval: 0.2) }
                } while tries < hoverTries && marker.exists
            case ("drag", 6):
                at(values[0], values[1]).press(
                    forDuration: values[4], thenDragTo: at(values[2], values[3]), withVelocity: .default,
                    thenHoldForDuration: values[5])
            case ("pressdrag", 5):
                at(values[0], values[1]).press(forDuration: values[4], thenDragTo: at(values[2], values[3]))
            case ("tappair", 3):
                let target = at(values[0], values[1])
                target.tap()
                Thread.sleep(forTimeInterval: values[2])
                target.tap()
            case ("doubletap", 2):
                at(values[0], values[1]).doubleTap()
            case ("sleep", 1):
                Thread.sleep(forTimeInterval: values[0])
            case ("key", _) where words.count >= 2:
                let flags: XCUIElement.KeyModifierFlags = words.contains("command") ? .command : []
                app.typeKey(keyName(words[1]), modifierFlags: flags)
            case ("@hold", _):
                continue
            default:
                XCTFail("drive step not understood: \(step)")
            }
        }
    }

    func keyName(_ name: String) -> String {
        switch name {
        case "down": return XCUIKeyboardKey.downArrow.rawValue
        case "up": return XCUIKeyboardKey.upArrow.rawValue
        case "left": return XCUIKeyboardKey.leftArrow.rawValue
        case "right": return XCUIKeyboardKey.rightArrow.rawValue
        case "return": return XCUIKeyboardKey.return.rawValue
        case "escape": return XCUIKeyboardKey.escape.rawValue
        case "tab": return XCUIKeyboardKey.tab.rawValue
        case "space": return XCUIKeyboardKey.space.rawValue
        default: return name
        }
    }
}
