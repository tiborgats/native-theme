package dev.nativetheme.androidhost

import android.content.Intent
import android.os.SystemClock
import android.view.MotionEvent
import android.view.ViewConfiguration
import androidx.compose.foundation.layout.size
import androidx.compose.material3.NonInteractiveScrollbarDefaults
import androidx.test.core.app.ActivityScenario
import java.io.File
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference
import kotlin.math.ceil
import org.junit.Test

/**
 * The frame passes of the 0.8.5 probe plan:
 * - [scroll] and [motion] (P-6, device clock): MainActivity's "scroll" and
 *   "motion" probes sampled per frame while `input swipe` drags past the
 *   top and the end, flings, a held pull at the top released without
 *   velocity (the stretch), and the switch and checkbox toggle, at the
 *   animator scale run.sh set; [night] switches night mode while the
 *   activity runs;
 * - [dialog] (P-11, device clock): an AlertDialog opened and dismissed,
 *   sampled from the screen, then opened and dismissed again under
 *   screenrecord (the display's frames, every window and the dim layer).
 * They run without a compose test rule: a rule would put every composition
 * of the process on its test clock (P-8's frames are in [FrameClockTest]).
 */
class FrameTest {
    private fun probeIntent(name: String): Intent =
        Intent(Probe.instrumentation.targetContext, MainActivity::class.java).putExtra(MainActivity.PROBE, name)

    /** Waits up to 10 s for [names] to have rectangles in [ProbeLog.rects]. */
    private fun awaitRects(vararg names: String): Boolean {
        val until = SystemClock.uptimeMillis() + 10_000
        while (SystemClock.uptimeMillis() < until) {
            if (names.all { ProbeLog.rects.containsKey(it) }) {
                Thread.sleep(500)
                return true
            }
            Thread.sleep(100)
        }
        return false
    }

    private fun sample(sampler: FrameSampler, action: () -> Unit) {
        Probe.instrumentation.runOnMainSync { sampler.start() }
        action()
        sampler.await()
    }

    @Test
    fun scroll() {
        val dir = Probe.dir("P-6")
        val text = StringBuilder()
        ProbeLog.reset()
        ActivityScenario.launch<MainActivity>(probeIntent("scroll")).use { scenario ->
            var activity: MainActivity? = null
            scenario.onActivity { activity = it }
            val host = checkNotNull(activity) { "no activity" }
            val ready = awaitRects("list", "item0")
            val density = host.resources.displayMetrics.density
            val thickness = NonInteractiveScrollbarDefaults.Thickness.value * density
            val inset = NonInteractiveScrollbarDefaults.CrossAxisTrackInset.value * density
            text.append(
                Probe.contextTable(
                    "P-6", host, "device",
                    listOf(
                        "ready" to ready,
                        "scrollbar_thickness_dp" to NonInteractiveScrollbarDefaults.Thickness.value,
                        "scrollbar_cross_axis_inset_dp" to NonInteractiveScrollbarDefaults.CrossAxisTrackInset.value,
                        "scrollbar_fade_delay_ms" to NonInteractiveScrollbarDefaults.ThumbFadeDelayMillis,
                        "scrollbar_fade_duration_ms" to NonInteractiveScrollbarDefaults.ThumbFadeDurationMillis,
                        "scrollbar_source" to "NonInteractiveScrollbarDefaults",
                    ),
                )
            )
            val list = ProbeLog.rects["list"] ?: intArrayOf(0, 0, 0, 0)
            val origin = IntArray(2).also { host.window.decorView.getLocationOnScreen(it) }
            val width = list[2] - list[0]
            val height = list[3] - list[1]
            val cx = (list[0] + list[2]) / 2
            val lines = listOf(
                Line("c25", true, list[0] + width / 4 - origin[0]),
                Line("c50", true, cx - origin[0]),
                Line("c75", true, list[0] + 3 * width / 4 - origin[0]),
                Line("scrollbar", true, list[2] - 1 - (inset + thickness / 2).toInt() - origin[0]),
            )
            val readout = {
                val state = ProbeLog.listState
                if (state == null) {
                    listOf("list_state" to "none")
                } else {
                    listOf(
                        "first_visible_item" to state.firstVisibleItemIndex,
                        "first_visible_offset_px" to state.firstVisibleItemScrollOffset,
                        "first_item_size_px" to state.layoutInfo.visibleItemsInfo.firstOrNull()?.size,
                        "scroll_in_progress" to state.isScrollInProgress,
                    )
                }
            }
            val top = list[1] + height / 4
            val bottom = list[1] + 3 * height / 4
            val cases = listOf(
                Triple("overscroll_top", "input swipe $cx $top $cx $bottom 400", 1800L),
                Triple("fling", "input swipe $cx $bottom $cx $top 60", 3500L),
                Triple("overscroll_end", "input swipe $cx $bottom $cx $top 400", 1800L),
            )
            for ((case, command, duration) in cases) {
                if (case == "overscroll_end") {
                    Probe.instrumentation.runOnMainSync { ProbeLog.listState?.requestScrollToItem(99) }
                    Thread.sleep(1500)
                }
                ProbeLog.drain()
                val sampler = FrameSampler(host, lines, duration, readout = readout)
                var output = ""
                var sent = 0L
                sample(sampler) {
                    Thread.sleep(100)
                    sent = SystemClock.uptimeMillis()
                    output = Probe.shell(command)
                }
                text.append(
                    Toml.record(
                        listOf(
                            "specimen" to case,
                            "property" to "input",
                            "command" to command,
                            "command_output" to output,
                            "sent_ms" to sent - sampler.startMs,
                            "events" to ProbeLog.drain(),
                            "clock" to "device",
                            "rows" to listOf("backlog 2589", "goal layout: scroll edge fade"),
                        )
                    )
                )
                text.append(sampler.write(dir, "scroll-$case", case, listOf("backlog 2589")))
                Thread.sleep(1000)
            }
            text.append(stretch(host, list, cx, lines, readout, dir))
        }
        File(dir, "scroll.toml").writeText(text.toString())
    }

    /**
     * P-6 "stretch_top": the list at its top, one touch held down and pulled
     * down plateau by plateau ([STRETCH_PULLS_PX] from the touch-down point,
     * [STRETCH_STEP_PX] per [STRETCH_STEP_MS] between them, each held
     * [STRETCH_HOLD_MS]), then lifted where it stands, so the release starts
     * without velocity; sampled per frame from before the touch to
     * [STRETCH_SAMPLE_MS], each sample with the pull and the phase at that
     * frame. The rows' bottom marks in the column strips give the stretch.
     */
    private fun stretch(host: MainActivity, list: IntArray, cx: Int, lines: List<Line>, listReadout: () -> List<Pair<String, Any?>>, dir: File): String {
        Probe.instrumentation.runOnMainSync { ProbeLog.listState?.requestScrollToItem(0) }
        Thread.sleep(1500)
        ProbeLog.drain()
        val pull = AtomicInteger(-1)
        val phase = AtomicReference("rest")
        val x = cx.toFloat()
        val downY = (list[1] + STRETCH_START_PX).toFloat()
        val sampler = FrameSampler(host, lines, STRETCH_SAMPLE_MS, readout = {
            listReadout() + listOf<Pair<String, Any?>>("pull_px" to pull.get(), "phase" to phase.get())
        })
        val injected = mutableListOf<String>()
        var downMs = 0L
        var upMs = 0L
        sample(sampler) {
            Thread.sleep(200)
            downMs = SystemClock.uptimeMillis()
            if (!Probe.touch(MotionEvent.ACTION_DOWN, x, downY, downMs)) injected.add("down not injected")
            pull.set(0)
            phase.set("pull")
            var pulled = 0
            for (target in STRETCH_PULLS_PX) {
                phase.set("pull")
                while (pulled < target) {
                    pulled = minOf(pulled + STRETCH_STEP_PX, target)
                    Thread.sleep(STRETCH_STEP_MS)
                    if (!Probe.touch(MotionEvent.ACTION_MOVE, x, downY + pulled, downMs)) injected.add("move $pulled not injected")
                    pull.set(pulled)
                }
                phase.set("hold $target")
                Thread.sleep(STRETCH_HOLD_MS)
            }
            upMs = SystemClock.uptimeMillis()
            if (!Probe.touch(MotionEvent.ACTION_UP, x, downY + pulled, downMs)) injected.add("up not injected")
            phase.set("released")
        }
        val text = StringBuilder()
        text.append(
            Toml.record(
                listOf(
                    "specimen" to "stretch_top",
                    "property" to "input",
                    "x_px" to cx,
                    "down_y_px" to downY.toInt(),
                    "pulls_px" to STRETCH_PULLS_PX.toList(),
                    "step_px" to STRETCH_STEP_PX,
                    "step_ms" to STRETCH_STEP_MS,
                    "hold_ms" to STRETCH_HOLD_MS,
                    "touch_slop_px" to ViewConfiguration.get(host).scaledTouchSlop,
                    "down_ms" to downMs - sampler.startMs,
                    "up_ms" to upMs - sampler.startMs,
                    "row_mark_dp" to ROW_MARK_DP,
                    "injection_errors" to injected.toList(),
                    "events" to ProbeLog.drain(),
                    "source" to "UiAutomation.injectInputEvent (touch screen), one gesture",
                    "clock" to "device",
                    "rows" to listOf("MAT-83", "goal layout: overscroll (stretch)"),
                )
            )
        )
        text.append(sampler.write(dir, "scroll-stretch_top", "stretch_top", listOf("MAT-83", "goal layout: overscroll (stretch)")))
        return text.toString()
    }

    @Test
    fun motion() {
        val dir = Probe.dir("P-6")
        val text = StringBuilder()
        ProbeLog.reset()
        Probe.instrumentation.runOnMainSync { ProbeLog.toggle = false }
        ActivityScenario.launch<MainActivity>(probeIntent("motion")).use { scenario ->
            var activity: MainActivity? = null
            scenario.onActivity { activity = it }
            val host = checkNotNull(activity) { "no activity" }
            val ready = awaitRects("switch", "checkbox")
            text.append(Probe.contextTable("P-6", host, "device", listOf("ready" to ready)))
            val origin = IntArray(2).also { host.window.decorView.getLocationOnScreen(it) }
            val switch = ProbeLog.rects["switch"] ?: intArrayOf(0, 0, 0, 0)
            val checkbox = ProbeLog.rects["checkbox"] ?: intArrayOf(0, 0, 0, 0)
            val lines = listOf(
                Line("switch", false, (switch[1] + switch[3]) / 2 - origin[1]),
                Line("checkbox", false, (checkbox[1] + checkbox[3]) / 2 - origin[1]),
            )
            for ((case, value) in listOf("on" to true, "off" to false)) {
                val sampler = FrameSampler(host, lines, 1200)
                Probe.instrumentation.runOnMainSync {
                    sampler.start()
                    ProbeLog.toggle = value
                }
                sampler.await()
                text.append(sampler.write(dir, "motion-$case", "switch_checkbox_$case", listOf("L218", "MAT-2", "goal switch")))
                Thread.sleep(500)
            }
        }
        File(dir, "motion-scale.toml").writeText(text.toString())
    }

    @Test
    fun night() {
        val dir = Probe.dir("P-6")
        val text = StringBuilder()
        ProbeLog.reset()
        ActivityScenario.launch<MainActivity>(probeIntent("motion")).use { scenario ->
            var activity: MainActivity? = null
            scenario.onActivity { activity = it }
            val host = checkNotNull(activity) { "no activity" }
            val ready = awaitRects("band")
            text.append(Probe.contextTable("P-6", host, "device", listOf("ready" to ready)))
            val band = ProbeLog.rects["band"] ?: intArrayOf(0, 0, 0, 0)
            val lines = listOf(Line("band", false, (band[1] + band[3]) / 2))
            for ((case, mode) in listOf("night_on" to "yes", "night_off" to "no")) {
                ProbeLog.drain()
                val sampler = FrameSampler(null, lines, 3000, screen = true)
                var output = ""
                sample(sampler) {
                    Thread.sleep(300)
                    output = Probe.shell("cmd uimode night $mode")
                }
                text.append(
                    Toml.record(
                        listOf(
                            "specimen" to case,
                            "property" to "input",
                            "command" to "cmd uimode night $mode",
                            "command_output" to output,
                            "events" to ProbeLog.drain(),
                            "events_note" to "onCreate after the command: the activity was recreated",
                            "clock" to "device",
                            "rows" to listOf("goal motion_tokens: theme change policy"),
                        )
                    )
                )
                text.append(sampler.write(dir, "night-$case", case, listOf("goal motion_tokens: theme change policy")))
                Thread.sleep(1000)
            }
        }
        File(dir, "night.toml").writeText(text.toString())
    }

    @Test
    fun dialog() {
        val dir = Probe.dir("P-11")
        val text = StringBuilder()
        ProbeLog.reset()
        Probe.instrumentation.runOnMainSync { ProbeLog.toggle = false }
        ActivityScenario.launch<MainActivity>(probeIntent("dialog")).use { scenario ->
            var activity: MainActivity? = null
            scenario.onActivity { activity = it }
            val host = checkNotNull(activity) { "no activity" }
            val ready = awaitRects("behind")
            // The longest of the three animation scales run.sh set (1 at the default settings): the
            // sampling, the waits and the recordings are stretched by it.
            val scale = listOf("animator_duration_scale", "transition_animation_scale", "window_animation_scale")
                .mapNotNull { Probe.shell("settings get global $it").toFloatOrNull() }
                .fold(1f) { longest, value -> maxOf(longest, value) }
            text.append(Probe.contextTable("P-11", host, "device", listOf("ready" to ready, "time_stretch" to scale)))
            val bounds = host.windowManager.currentWindowMetrics.bounds
            val lines = listOf(
                Line("row_middle", false, bounds.height() / 2),
                Line("column_middle", true, bounds.width() / 2),
            )
            for ((case, value) in listOf("open" to true, "dismiss" to false)) {
                ProbeLog.drain()
                val sampler = FrameSampler(null, lines, (1500 * scale).toLong(), screen = true)
                sample(sampler) {
                    Thread.sleep(200)
                    Probe.instrumentation.runOnMainSync { ProbeLog.toggle = value }
                }
                Thread.sleep((1000 * scale).toLong())
                val rect = ProbeLog.rects["dialog"]
                text.append(
                    Toml.record(
                        listOf(
                            "specimen" to "dialog.$case",
                            "property" to "rest",
                            "dialog_screen_px" to rect,
                            "events" to ProbeLog.drain(),
                            "clock" to "device",
                            "rows" to listOf("goal dialog", "L173", "MAT-6"),
                        )
                    )
                )
                text.append(sampler.write(dir, "dialog-$case", "dialog.$case", listOf("goal dialog", "L173", "MAT-6")))
                if (value) {
                    val screen = Probe.screenshot()
                    if (screen != null) Probe.savePng(screen, File(dir, "dialog-open-rest.png"))
                }
            }
            // The same open and dismiss again, recorded by screenrecord at the display's frame rate
            // (UiAutomation's screenshots above stall 40 to 117 ms while the dialog's window comes and goes).
            Probe.shell("mkdir -p $RECORDS")
            for ((case, value) in listOf("open" to true, "dismiss" to false)) {
                ProbeLog.drain()
                val file = "$RECORDS/P-11-${Probe.variant}-dialog_$case.mp4"
                val limit = RECORD_LIMIT_S + ceil(2 * scale).toInt()
                val command = "screenrecord --verbose --bit-rate $RECORD_BIT_RATE --time-limit $limit $file"
                var output = ""
                val recorder = Thread { output = Probe.shell(command) }
                val startMs = SystemClock.uptimeMillis()
                recorder.start()
                // The toggle waits until the recording's file exists, then RECORD_LEAD_MS (run 51672977470:
                // run 2's open recording kept one frame of the motion).
                var fileMs = -1L
                val until = startMs + RECORD_START_WAIT_MS
                while (SystemClock.uptimeMillis() < until) {
                    if (Probe.shell("ls $file") == file) {
                        fileMs = SystemClock.uptimeMillis() - startMs
                        break
                    }
                    Thread.sleep(50)
                }
                Thread.sleep(RECORD_LEAD_MS)
                var toggleMs = 0L
                Probe.instrumentation.runOnMainSync {
                    toggleMs = SystemClock.uptimeMillis()
                    ProbeLog.toggle = value
                }
                recorder.join((limit + 10) * 1000L)
                val endMs = SystemClock.uptimeMillis()
                text.append(
                    Toml.record(
                        listOf(
                            "specimen" to "dialog.$case",
                            "property" to "screen_record",
                            "file" to file,
                            "pulled_as" to "run<N>/records/${file.substringAfterLast('/')}",
                            "command" to command,
                            "command_output" to output,
                            "recorder_alive" to recorder.isAlive,
                            "file_seen_ms" to fileMs,
                            "toggle_ms" to toggleMs - startMs,
                            "end_ms" to endMs - startMs,
                            "times" to "ms after the recorder's thread started (uptime)",
                            "events" to ProbeLog.drain(),
                            "clock" to "device",
                            "rows" to listOf("MAT-101", "goal dialog: entrance and exit"),
                        )
                    )
                )
                Thread.sleep((1000 * scale).toLong())
            }
        }
        File(dir, "dialog-motion.toml").writeText(text.toString())
    }

    companion object {
        /** Where P-11's screen recordings go on the device (run.sh pulls the folder). */
        const val RECORDS = "/data/local/tmp/records"
        const val RECORD_BIT_RATE = 20_000_000
        const val RECORD_LIMIT_S = 4
        const val RECORD_LEAD_MS = 1000L
        const val RECORD_START_WAIT_MS = 5000L

        /** P-6 stretch_top's touch-down point below the list's top, and its pulls from there, in px. */
        const val STRETCH_START_PX = 60
        val STRETCH_PULLS_PX = intArrayOf(32, 64, 128, 256, 384, 512, 640)
        const val STRETCH_STEP_PX = 8
        const val STRETCH_STEP_MS = 16L
        const val STRETCH_HOLD_MS = 400L
        const val STRETCH_SAMPLE_MS = 9000L
    }

}
