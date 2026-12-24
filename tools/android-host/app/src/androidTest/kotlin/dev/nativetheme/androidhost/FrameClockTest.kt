package dev.nativetheme.androidhost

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
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.isPopup
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ActivityScenario
import java.io.File
import org.junit.Rule
import org.junit.Test

/**
 * P-8 of the 0.8.5 probe plan, on Compose's test clock, frame by frame: a
 * checkbox, a radio button, a switch, a menu, a tooltip, a switch's press and
 * release and Compose's ripple() pressed and released, each captured every
 * frame for [FRAMES] frames after the change. In a class of its own: its
 * rule puts every composition of the process on the test clock, which the
 * device-clock passes of [FrameTest] must not have.
 */
class FrameClockTest {
    @get:Rule
    val rule = createEmptyComposeRule()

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
        val change: ComposeTestRule.(MutableState<Boolean>) -> Unit = { flag -> runOnUiThread { flag.value = !flag.value } },
        val composable: @Composable (MutableState<Boolean>) -> Unit,
    )

    /**
     * Runs [cases] in one fresh activity on the test clock, frame by frame. A
     * press goes in an activity of its own: a platform ripple host reused
     * after a pressed node left the composition draws nothing (CaptureTest).
     */
    private fun ComposeTestRule.inActivity(dir: File, cases: List<FrameCase>) {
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
                frameStrip(dir, case.name, case.popup, case.deviceClock, text)
                File(dir, "frames-${case.name}.toml").writeText(text.toString())
            }
            runOnUiThread { content.value = {} }
            mainClock.autoAdvance = true
            waitForIdle()
        }
    }

    @Test
    fun frames(): Unit = with(rule) {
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

    private fun ComposeTestRule.settle() {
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
    private fun ComposeTestRule.frameStrip(dir: File, name: String, popup: Boolean, deviceClock: Boolean, text: StringBuilder) {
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
                        "device_ms" to if (deviceClock) SystemClock.uptimeMillis() - startUptime else null,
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
