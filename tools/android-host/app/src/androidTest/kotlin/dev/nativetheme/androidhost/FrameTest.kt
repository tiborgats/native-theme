package dev.nativetheme.androidhost

import android.content.Intent
import android.graphics.Bitmap
import android.os.SystemClock
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.IconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NonInteractiveScrollbarDefaults
import androidx.compose.material3.PlainTooltip
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TooltipAnchorPosition
import androidx.compose.material3.TooltipBox
import androidx.compose.material3.TooltipDefaults
import androidx.compose.material3.lightColorScheme
import androidx.compose.material3.rememberTooltipState
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.isPopup
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runEmptyComposeUiTest
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ActivityScenario
import java.io.File
import org.junit.Test

/**
 * The frame passes of the 0.8.5 probe plan:
 * - [scroll] and [motion] (P-6, device clock): MainActivity's "scroll" and
 *   "motion" probes sampled per frame while `input swipe` drags past the
 *   top and the end, flings, and the switch and checkbox toggle, at the
 *   animator scale run.sh set; [night] switches night mode while the
 *   activity runs;
 * - [frames] (P-8, Compose's test clock, frame by frame): a checkbox, a radio
 *   button, a switch, a menu, a tooltip and Compose's ripple() captured each
 *   frame for [FRAMES] frames after the change;
 * - [dialog] (P-11, device clock): an AlertDialog opened and dismissed,
 *   sampled from the screen.
 * The device-clock methods run without a compose test rule: a rule would put
 * every composition of the process on its test clock.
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
        }
        File(dir, "scroll.toml").writeText(text.toString())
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
            text.append(Probe.contextTable("P-11", host, "device", listOf("ready" to ready)))
            val bounds = host.windowManager.currentWindowMetrics.bounds
            val lines = listOf(
                Line("row_middle", false, bounds.height() / 2),
                Line("column_middle", true, bounds.width() / 2),
            )
            for ((case, value) in listOf("open" to true, "dismiss" to false)) {
                ProbeLog.drain()
                val sampler = FrameSampler(null, lines, 1500, screen = true)
                sample(sampler) {
                    Thread.sleep(200)
                    Probe.instrumentation.runOnMainSync { ProbeLog.toggle = value }
                }
                Thread.sleep(1000)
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
        }
        File(dir, "dialog-motion.toml").writeText(text.toString())
    }

    /**
     * One case of [frames]: [composable] shown (unless [reuse]) and brought to
     * rest, then [change] and the frames after it.
     */
    private class FrameCase(
        val name: String,
        val initial: Boolean,
        val popup: Boolean,
        val deviceClock: Boolean,
        val reuse: Boolean = false,
        val change: ComposeUiTest.(MutableState<Boolean>) -> Unit = { flag -> runOnUiThread { flag.value = !flag.value } },
        val composable: @Composable (MutableState<Boolean>) -> Unit,
    )

    /**
     * Runs [cases] in one fresh activity on the test clock, frame by frame. A
     * press goes in an activity of its own: a platform ripple host reused
     * after a pressed node left the composition draws nothing (CaptureTest).
     */
    @OptIn(ExperimentalTestApi::class)
    private fun ComposeUiTest.inActivity(dir: File, cases: List<FrameCase>) {
        val content = mutableStateOf<@Composable () -> Unit>({})
        ActivityScenario.launch(ComponentActivity::class.java).use { scenario ->
            var launched: ComponentActivity? = null
            scenario.onActivity { activity ->
                launched = activity
                activity.setContent { Box(Modifier.windowInsetsPadding(WindowInsets.safeDrawing)) { content.value() } }
            }
            mainClock.autoAdvance = true
            waitForIdle()
            val host = checkNotNull(launched) { "no activity" }
            mainClock.autoAdvance = false
            val flag = mutableStateOf(false)
            for (case in cases) {
                if (!case.reuse) {
                    runOnUiThread { flag.value = case.initial }
                    runOnUiThread {
                        content.value = {
                            MaterialTheme(colorScheme = lightColorScheme()) {
                                Surface(Modifier.testTag(SHEET_TAG).padding(48.dp)) { case.composable(flag) }
                            }
                        }
                    }
                    settle()
                }
                val text = StringBuilder(
                    Probe.contextTable("P-8", host, if (case.deviceClock) "device" else "compose-test", listOf("frames" to FRAMES))
                )
                case.change(this, flag)
                frameStrip(dir, case.name, case.popup, text)
                File(dir, "frames-${case.name}.toml").writeText(text.toString())
            }
            runOnUiThread { content.value = {} }
            mainClock.autoAdvance = true
            waitForIdle()
        }
    }

    @OptIn(ExperimentalTestApi::class)
    @Test
    fun frames() = runEmptyComposeUiTest {
        val dir = Probe.dir("P-8")
        inActivity(
            dir,
            listOf(
                FrameCase("checkbox-on", false, false, false) { Checkbox(checked = it.value, onCheckedChange = null) },
                FrameCase("checkbox-off", true, false, false) { Checkbox(checked = it.value, onCheckedChange = null) },
                FrameCase("radio-select", false, false, false) { RadioButton(selected = it.value, onClick = null) },
                FrameCase("switch-on", false, false, false) { Switch(checked = it.value, onCheckedChange = null) },
                FrameCase("switch-off", true, false, false) { Switch(checked = it.value, onCheckedChange = null) },
                FrameCase("menu-open", false, true, false) { MenuSpecimen(it) },
                FrameCase("menu-close", true, true, false) { MenuSpecimen(it) },
                FrameCase("tooltip-show", false, true, false) { TooltipSpecimen(it) },
                FrameCase("tooltip-hide", true, true, false) { TooltipSpecimen(it) },
            ),
        )
        val switchSource = MutableInteractionSource()
        val switchPress = PressInteraction.Press(Offset(20f, 20f))
        inActivity(
            dir,
            listOf(
                FrameCase("switch-pressed", false, false, true, change = { runOnUiThread { check(switchSource.tryEmit(switchPress)) } }) {
                    Switch(checked = it.value, onCheckedChange = {}, interactionSource = switchSource)
                },
                FrameCase("switch-released", false, false, true, reuse = true, change = {
                    runOnUiThread { check(switchSource.tryEmit(PressInteraction.Release(switchPress))) }
                }) { Switch(checked = it.value, onCheckedChange = {}, interactionSource = switchSource) },
            ),
        )
        val rippleSource = MutableInteractionSource()
        val ripplePress = PressInteraction.Press(Offset(60f, 40f))
        inActivity(
            dir,
            listOf(
                FrameCase("ripple-press", false, false, true, change = { runOnUiThread { check(rippleSource.tryEmit(ripplePress)) } }) {
                    RippleSpecimen(rippleSource)
                },
                FrameCase("ripple-release", false, false, true, reuse = true, change = {
                    runOnUiThread { check(rippleSource.tryEmit(PressInteraction.Release(ripplePress))) }
                }) { RippleSpecimen(rippleSource) },
            ),
        )
    }

    @Composable
    private fun MenuSpecimen(flag: MutableState<Boolean>) {
        Box {
            Text("Anchor")
            DropdownMenu(expanded = flag.value, onDismissRequest = {}) {
                DropdownMenuItem(text = { Text("Item one") }, onClick = {})
                DropdownMenuItem(text = { Text("Item two") }, onClick = {})
            }
        }
    }

    @OptIn(ExperimentalMaterial3Api::class)
    @Composable
    private fun TooltipSpecimen(flag: MutableState<Boolean>) {
        val state = rememberTooltipState(isPersistent = true)
        LaunchedEffect(flag.value) { if (flag.value) state.show() else state.dismiss() }
        Box(Modifier.padding(top = 64.dp)) {
            TooltipBox(
                positionProvider = TooltipDefaults.rememberTooltipPositionProvider(TooltipAnchorPosition.Above),
                tooltip = { PlainTooltip { Text("Tooltip") } },
                state = state,
            ) {
                IconButton(onClick = {}) { Icon(DotIcon, contentDescription = "Anchor") }
            }
        }
    }

    @Composable
    private fun RippleSpecimen(source: MutableInteractionSource) {
        Box(Modifier.size(120.dp, 80.dp).clickable(interactionSource = source, indication = ripple(), onClick = {}))
    }

    private fun ComposeUiTest.settle() {
        repeat(SETTLE_FRAMES) {
            mainClock.advanceTimeByFrame()
            waitForIdle()
        }
    }

    /**
     * Captures [FRAMES] frames from the change on: the specimen, or the open
     * popup when [popup] (none, a frame of its own height left empty), into
     * frames-<name>.png, the frames one under the other at the size of the
     * largest; each frame's test-clock and device times, size and the pixels
     * changed from the frame before.
     */
    private fun ComposeUiTest.frameStrip(dir: File, name: String, popup: Boolean, text: StringBuilder) {
        val start = mainClock.currentTime
        val startUptime = SystemClock.uptimeMillis()
        val frames = mutableListOf<Bitmap?>()
        for (frame in 0..FRAMES) {
            waitForIdle()
            val bitmap = if (popup) {
                val nodes = onAllNodes(isPopup()).fetchSemanticsNodes()
                if (nodes.isEmpty()) null else Probe.software(onAllNodes(isPopup())[0].captureToImage().asAndroidBitmap())
            } else {
                Probe.software(onNodeWithTag(SHEET_TAG).captureToImage().asAndroidBitmap())
            }
            frames.add(bitmap)
            var changed: Int? = null
            val previous = frames.getOrNull(frame - 1)
            if (bitmap != null && previous != null && previous.width == bitmap.width && previous.height == bitmap.height) {
                val a = IntArray(bitmap.width * bitmap.height).also { bitmap.getPixels(it, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height) }
                val b = IntArray(previous.width * previous.height).also { previous.getPixels(it, 0, previous.width, 0, 0, previous.width, previous.height) }
                changed = a.indices.count { a[it] != b[it] }
            }
            text.append(
                Toml.record(
                    listOf(
                        "specimen" to name,
                        "property" to "frame",
                        "frame" to frame,
                        "clock_ms" to mainClock.currentTime - start,
                        "device_ms" to SystemClock.uptimeMillis() - startUptime,
                        "present" to (bitmap != null),
                        "px" to bitmap?.let { intArrayOf(it.width, it.height) },
                        "changed_from_previous_px" to changed,
                        "rows" to listOf("MAT-23", "K178", "MAT-17", "MAT-29", "goal switch"),
                    )
                )
            )
            mainClock.advanceTimeByFrame()
        }
        val width = frames.maxOfOrNull { it?.width ?: 0 } ?: 0
        val height = frames.maxOfOrNull { it?.height ?: 0 } ?: 0
        if (width > 0 && height > 0) {
            val strip = Bitmap.createBitmap(width, height * frames.size, Bitmap.Config.ARGB_8888)
            val canvas = android.graphics.Canvas(strip)
            for ((index, bitmap) in frames.withIndex()) {
                if (bitmap != null) canvas.drawBitmap(bitmap, 0f, (index * height).toFloat(), null)
            }
            Probe.savePng(strip, File(dir, "frames-$name.png"))
            text.append(
                Toml.record(
                    listOf(
                        "specimen" to name,
                        "property" to "strip",
                        "png" to "frames-$name.png",
                        "frame_px" to intArrayOf(width, height),
                        "layout" to "frame n at y = n * frame height, left-aligned; an absent frame left transparent",
                    )
                )
            )
        }
    }

    companion object {
        /** Frames captured after a change: 63 frames of 16 ms on the test clock, past 1000 ms. */
        const val FRAMES = 63

        /** Frames advanced before a change, for the specimen to come to rest. */
        const val SETTLE_FRAMES = 90
    }
}
