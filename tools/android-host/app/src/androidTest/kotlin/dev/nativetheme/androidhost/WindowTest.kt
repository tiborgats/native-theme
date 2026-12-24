package dev.nativetheme.androidhost

import android.accessibilityservice.AccessibilityService
import android.app.Activity
import android.content.Intent
import android.graphics.Bitmap
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.view.KeyEvent
import android.view.PixelCopy
import android.view.RoundedCorner
import android.view.WindowInsets
import androidx.test.core.app.ActivityScenario
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.Test

/**
 * P-10 of the 0.8.5 probe plan, on the device's clock: MainActivity's
 * "window" probe. The display's rounded corners; the window's insets of
 * each type; the window's own pixels (PixelCopy) with a Tab-focused button,
 * before the notification shade opens, while it is open (the window has lost
 * the focus) and after it closed, and the pixels that changed; then the
 * activity started again by `am start --windowingMode` in the freeform (5)
 * and multi-window (6) modes, what mode, bounds and caption-bar inset it
 * got, and a screenshot. Into window.toml and window-*.png.
 */
class WindowTest {
    private fun copy(activity: Activity): Pair<Bitmap?, Int> {
        val view = activity.window.decorView
        if (view.width <= 0 || view.height <= 0) return null to -1
        val bitmap = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
        val thread = HandlerThread("window-copy").also { it.start() }
        val latch = CountDownLatch(1)
        var result = -1
        PixelCopy.request(activity.window, bitmap, { code ->
            result = code
            latch.countDown()
        }, Handler(thread.looper))
        latch.await(5, TimeUnit.SECONDS)
        thread.quitSafely()
        return (if (result == PixelCopy.SUCCESS) bitmap else null) to result
    }

    private fun differing(a: Bitmap?, b: Bitmap?): Int? {
        if (a == null || b == null || a.width != b.width || a.height != b.height) return null
        val pa = IntArray(a.width * a.height).also { a.getPixels(it, 0, a.width, 0, 0, a.width, a.height) }
        val pb = IntArray(b.width * b.height).also { b.getPixels(it, 0, b.width, 0, 0, b.width, b.height) }
        return pa.indices.count { pa[it] != pb[it] }
    }

    private fun insets(activity: Activity): List<Pair<String, Any?>> {
        val entries = mutableListOf<Pair<String, Any?>>()
        Probe.instrumentation.runOnMainSync {
            val insets = activity.window.decorView.rootWindowInsets
            entries.add("root_window_insets" to (insets != null))
            if (insets != null) {
                for ((name, type) in listOf(
                    "status_bars" to WindowInsets.Type.statusBars(),
                    "navigation_bars" to WindowInsets.Type.navigationBars(),
                    "caption_bar" to WindowInsets.Type.captionBar(),
                    "system_bars" to WindowInsets.Type.systemBars(),
                    "display_cutout" to WindowInsets.Type.displayCutout(),
                    "tappable_element" to WindowInsets.Type.tappableElement(),
                    "system_gestures" to WindowInsets.Type.systemGestures(),
                    "mandatory_system_gestures" to WindowInsets.Type.mandatorySystemGestures(),
                    "ime" to WindowInsets.Type.ime(),
                )) {
                    val value = insets.getInsets(type)
                    entries.add("${name}_px" to intArrayOf(value.left, value.top, value.right, value.bottom))
                    if (name != "ime") {
                        val ignoring = insets.getInsetsIgnoringVisibility(type)
                        entries.add("${name}_ignoring_visibility_px" to intArrayOf(ignoring.left, ignoring.top, ignoring.right, ignoring.bottom))
                    }
                }
            }
            val bounds = activity.windowManager.currentWindowMetrics.bounds
            entries.add("window_bounds_px" to intArrayOf(bounds.left, bounds.top, bounds.right, bounds.bottom))
            entries.add("multi_window" to activity.isInMultiWindowMode)
            entries.add("has_window_focus" to activity.hasWindowFocus())
        }
        return entries
    }

    @Test
    fun window() {
        val dir = Probe.dir("P-10")
        val text = StringBuilder()
        ProbeLog.reset()
        val intent = Intent(Probe.instrumentation.targetContext, MainActivity::class.java).putExtra(MainActivity.PROBE, "window")
        ActivityScenario.launch<MainActivity>(intent).use { scenario ->
            var activity: MainActivity? = null
            scenario.onActivity { activity = it }
            val host = checkNotNull(activity) { "no activity" }
            val until = SystemClock.uptimeMillis() + 10_000
            while (!ProbeLog.rects.containsKey("button") && SystemClock.uptimeMillis() < until) Thread.sleep(100)
            Thread.sleep(1000)
            text.append(Probe.contextTable("P-10", host, "device"))
            val display = host.display
            for ((name, position) in listOf(
                "top_left" to RoundedCorner.POSITION_TOP_LEFT,
                "top_right" to RoundedCorner.POSITION_TOP_RIGHT,
                "bottom_right" to RoundedCorner.POSITION_BOTTOM_RIGHT,
                "bottom_left" to RoundedCorner.POSITION_BOTTOM_LEFT,
            )) {
                val corner = display?.getRoundedCorner(position)
                text.append(
                    Toml.record(
                        listOf(
                            "specimen" to "display",
                            "part" to name,
                            "property" to "rounded_corner",
                            "present" to (corner != null),
                            "radius_px" to corner?.radius,
                            "center_px" to corner?.let { intArrayOf(it.center.x, it.center.y) },
                            "source" to "Display.getRoundedCorner",
                            "rows" to listOf("goal window"),
                        )
                    )
                )
            }
            text.append(
                Toml.record(
                    listOf(
                        "specimen" to "window",
                        "property" to "insets",
                        "state" to "focused",
                        "maximum_window_bounds_px" to host.windowManager.maximumWindowMetrics.bounds.let { intArrayOf(it.left, it.top, it.right, it.bottom) },
                        "source" to "WindowInsets, WindowMetrics",
                        "rows" to listOf("goal window"),
                    ) + insets(host)
                )
            )
            // The window losing the focus (MAT-3, backlog 604): its own pixels before, while and after.
            Probe.instrumentation.sendKeyDownUpSync(KeyEvent.KEYCODE_TAB)
            Thread.sleep(1500)
            ProbeLog.drain()
            val before = copy(host)
            Probe.instrumentation.uiAutomation.performGlobalAction(AccessibilityService.GLOBAL_ACTION_NOTIFICATIONS)
            Thread.sleep(2500)
            val during = copy(host)
            val duringFocus = host.hasWindowFocus()
            Probe.instrumentation.uiAutomation.performGlobalAction(AccessibilityService.GLOBAL_ACTION_BACK)
            Thread.sleep(2500)
            val after = copy(host)
            for ((name, shot) in listOf("focused" to before, "shade_open" to during, "shade_closed" to after)) {
                shot.first?.let { Probe.savePng(it, File(dir, "window-$name.png")) }
            }
            text.append(
                Toml.record(
                    listOf(
                        "specimen" to "window",
                        "property" to "focus_loss",
                        "png_focused" to "window-focused.png",
                        "png_shade_open" to "window-shade_open.png",
                        "png_shade_closed" to "window-shade_closed.png",
                        "copy_results" to intArrayOf(before.second, during.second, after.second),
                        "has_window_focus_shade_open" to duringFocus,
                        "changed_px_focused_to_shade_open" to differing(before.first, during.first),
                        "changed_px_focused_to_shade_closed" to differing(before.first, after.first),
                        "events" to ProbeLog.drain(),
                        "source" to "PixelCopy of the window",
                        "clock" to "device",
                        "rows" to listOf("MAT-3", "backlog 604"),
                    )
                )
            )
            // The activity again in a freeform and a multi-window windowing mode (candidates, read back).
            for ((name, mode) in listOf("freeform" to 5, "multi_window" to 6)) {
                ProbeLog.drain()
                ProbeLog.activity = null
                val command = "am start --windowingMode $mode -f 0x18000000 -n ${host.packageName}/.MainActivity --es ${MainActivity.PROBE} window"
                val output = Probe.shell(command)
                val wait = SystemClock.uptimeMillis() + 5000
                while (ProbeLog.activity == null && SystemClock.uptimeMillis() < wait) Thread.sleep(100)
                Thread.sleep(2000)
                val started = ProbeLog.activity
                val entries = mutableListOf<Pair<String, Any?>>(
                    "specimen" to "window",
                    "property" to "windowing_mode",
                    "state" to name,
                    "command" to command,
                    "command_output" to output,
                    "started" to (started != null && started !== host),
                    "clock" to "device",
                    "rows" to listOf("goal window", "MAT-3"),
                )
                if (started != null && started !== host) {
                    entries.addAll(insets(started))
                    val screen = Probe.screenshot()
                    if (screen != null) {
                        Probe.savePng(screen, File(dir, "window-$name.png"))
                        entries.add("png" to "window-$name.png")
                    }
                    Probe.instrumentation.runOnMainSync { started.finish() }
                    Thread.sleep(1500)
                }
                entries.add("events" to ProbeLog.drain())
                text.append(Toml.record(entries))
            }
        }
        File(dir, "window.toml").writeText(text.toString())
    }
}
