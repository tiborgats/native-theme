package dev.nativetheme.androidhost

import android.content.Intent
import android.os.SystemClock
import android.view.MotionEvent
import androidx.test.core.app.ActivityScenario
import java.io.File
import org.junit.Test

/**
 * P-7 of the 0.8.5 probe plan, on the device's clock: MainActivity's
 * interaction probes (a menu, a list, a drawer, an exposed drop-down, a text
 * field, a top app bar, two tooltips, a long-press target) driven by `input`
 * key events, taps and swipes run as the shell user, and by a mouse pointer
 * injected through UiAutomation. Each step's command, its output and the
 * events the content logged (focus, clicks, selection, open and closed, the
 * field's value and selection, key events with their repeat count, a
 * tooltip shown or hidden) in ms from the step's start go to
 * interactions.toml, one `[[value]]` per step.
 */
class InteractionTest {
    /** One step: a name, the action (returns the command run and its output), and the wait after it. */
    private class Step(val name: String, val waitMs: Long = STEP_MS, val action: () -> Pair<String, String>)

    private fun key(vararg codes: String): Step {
        val command = if (codes.size == 1) "input keyevent ${codes[0]}" else "input keycombination ${codes.joinToString(" ")}"
        return Step(codes.joinToString("+")) { command to Probe.shell(command) }
    }

    private fun centre(name: String): Pair<Int, Int>? =
        ProbeLog.rects[name]?.let { (it[0] + it[2]) / 2 to (it[1] + it[3]) / 2 }

    private fun tap(name: String) = Step("tap $name") {
        val point = centre(name)
        if (point == null) "input tap ($name has no rectangle)" to "" else {
            val command = "input tap ${point.first} ${point.second}"
            command to Probe.shell(command)
        }
    }

    private fun hold(name: String, ms: Int, wait: Long = STEP_MS) = Step("hold $name $ms ms", wait) {
        val point = centre(name)
        if (point == null) "input swipe ($name has no rectangle)" to "" else {
            val command = "input swipe ${point.first} ${point.second} ${point.first} ${point.second} $ms"
            command to Probe.shell(command)
        }
    }

    private fun hover(name: String, wait: Long) = Step("hover $name", wait) {
        val point = centre(name)
        if (point == null) "mouse hover ($name has no rectangle)" to "" else {
            val first = Probe.mouseMove(point.first.toFloat(), point.second.toFloat())
            val second = Probe.mouseMove(point.first + 1f, point.second.toFloat())
            "mouse HOVER_MOVE ${point.first} ${point.second}" to "injected $first $second"
        }
    }

    private fun mouseAway(wait: Long) = Step("mouse away", wait) {
        val bounds = ProbeLog.activity?.windowManager?.currentWindowMetrics?.bounds
        if (bounds == null) "mouse away (no window)" to "" else {
            val x = bounds.right - 2f
            val y = bounds.bottom - 2f
            val moved = Probe.mouseMove(x, y)
            val exited = Probe.mouseMove(x, y, MotionEvent.ACTION_HOVER_EXIT)
            "mouse HOVER_MOVE, HOVER_EXIT $x $y" to "injected $moved $exited"
        }
    }

    private fun drive(probe: String, ready: String, steps: List<Step>) {
        val dir = Probe.dir("P-7")
        val text = StringBuilder()
        ProbeLog.reset()
        val intent = Intent(Probe.instrumentation.targetContext, MainActivity::class.java).putExtra(MainActivity.PROBE, probe)
        ActivityScenario.launch<MainActivity>(intent).use { scenario ->
            var activity: MainActivity? = null
            scenario.onActivity { activity = it }
            val host = checkNotNull(activity) { "no activity" }
            val until = SystemClock.uptimeMillis() + 10_000
            while (!ProbeLog.rects.containsKey(ready) && SystemClock.uptimeMillis() < until) Thread.sleep(100)
            Thread.sleep(STEP_MS)
            text.append(Probe.contextTable("P-7", host, "device", listOf("probe" to probe, "step_wait_ms" to STEP_MS)))
            text.append(record(probe, 0, "start", "", "", SystemClock.uptimeMillis()))
            for ((index, step) in steps.withIndex()) {
                val start = SystemClock.uptimeMillis()
                val (command, output) = runCatching { step.action() }.getOrElse { "error" to "${it.javaClass.simpleName}: ${it.message}" }
                Thread.sleep(step.waitMs)
                text.append(record(probe, index + 1, step.name, command, output, start))
            }
        }
        File(dir, "interactions-$probe.toml").writeText(text.toString())
    }

    private fun record(probe: String, index: Int, name: String, command: String, output: String, start: Long): String {
        val events = ProbeLog.drain().map { event ->
            val time = event.substringBefore(' ').toLongOrNull()
            if (time == null) event else "+${time - start} ms ${event.substringAfter(' ')}"
        }
        return Toml.record(
            listOf(
                "specimen" to probe,
                "property" to "step",
                "step" to index,
                "event" to name,
                "command" to command,
                "command_output" to output,
                "events" to events,
                "source" to "ProbeLog (the content's own log), ms from the step's start",
                "clock" to "device",
                "rows" to ROWS,
            )
        )
    }

    @Test
    fun menu() = drive(
        "menu", "anchor",
        listOf(
            key("KEYCODE_TAB"), key("KEYCODE_ENTER"), key("KEYCODE_DPAD_DOWN"), key("KEYCODE_DPAD_DOWN"),
            key("KEYCODE_DPAD_DOWN"), key("KEYCODE_DPAD_UP"), key("KEYCODE_MOVE_HOME"), key("KEYCODE_MOVE_END"),
            key("KEYCODE_PAGE_DOWN"), key("KEYCODE_ESCAPE"), key("KEYCODE_SPACE"), key("KEYCODE_ENTER"),
            tap("anchor"), hover("item0", 1000), hover("item1", 1000), mouseAway(500), tap("below"),
            tap("anchor"), tap("item1"),
        ),
    )

    @Test
    fun list() = drive(
        "list", "row0",
        listOf(
            key("KEYCODE_TAB"), key("KEYCODE_DPAD_DOWN"), key("KEYCODE_DPAD_DOWN"), key("KEYCODE_DPAD_DOWN"),
            key("KEYCODE_DPAD_DOWN"), key("KEYCODE_DPAD_UP"), key("KEYCODE_MOVE_HOME"), key("KEYCODE_MOVE_END"),
            key("KEYCODE_PAGE_UP"), key("KEYCODE_PAGE_DOWN"), key("KEYCODE_ENTER"), key("KEYCODE_SPACE"),
            key("KEYCODE_SHIFT_LEFT", "KEYCODE_TAB"), tap("row1"), key("KEYCODE_DPAD_DOWN"), hold("row2", 800),
        ),
    )

    @Test
    fun drawer() = drive(
        "drawer", "item0",
        listOf(
            key("KEYCODE_TAB"), key("KEYCODE_DPAD_DOWN"), key("KEYCODE_DPAD_DOWN"), key("KEYCODE_ENTER"),
            key("KEYCODE_TAB"), key("KEYCODE_SHIFT_LEFT", "KEYCODE_TAB"), key("KEYCODE_ESCAPE"), key("KEYCODE_TAB"),
        ),
    )

    @Test
    fun exposedDropdown() = drive(
        "exposed_dropdown", "field",
        listOf(
            key("KEYCODE_TAB"), key("KEYCODE_ENTER"), key("KEYCODE_DPAD_DOWN"), key("KEYCODE_DPAD_DOWN"),
            key("KEYCODE_ENTER"), key("KEYCODE_SPACE"), key("KEYCODE_DPAD_UP"), key("KEYCODE_ESCAPE"),
            key("KEYCODE_DPAD_DOWN"), tap("field"), tap("below"), tap("field"), tap("option2"),
        ),
    )

    @Test
    fun textField() = drive(
        "text_field", "field",
        listOf(
            key("KEYCODE_TAB"), key("KEYCODE_MOVE_HOME"), key("KEYCODE_MOVE_END"),
            key("KEYCODE_SHIFT_LEFT", "KEYCODE_DPAD_LEFT"), key("KEYCODE_SHIFT_LEFT", "KEYCODE_DPAD_LEFT"),
            key("KEYCODE_CTRL_LEFT", "KEYCODE_DPAD_LEFT"), key("KEYCODE_CTRL_LEFT", "KEYCODE_A"),
            key("KEYCODE_DPAD_RIGHT"), key("KEYCODE_SHIFT_LEFT", "KEYCODE_MOVE_HOME"),
            Step("longpress KEYCODE_DPAD_LEFT", 1500) {
                val command = "input keyevent --longpress KEYCODE_DPAD_LEFT"
                command to Probe.shell(command)
            },
            hold("field", 800, 1500), key("KEYCODE_ESCAPE"), key("KEYCODE_TAB"), key("KEYCODE_SHIFT_LEFT", "KEYCODE_TAB"),
        ),
    )

    @Test
    fun topAppBar() = drive(
        "top_app_bar", "navigation",
        listOf(
            key("KEYCODE_TAB"), key("KEYCODE_TAB"), key("KEYCODE_TAB"), key("KEYCODE_TAB"), key("KEYCODE_TAB"),
            key("KEYCODE_TAB"), key("KEYCODE_SHIFT_LEFT", "KEYCODE_TAB"), key("KEYCODE_DPAD_RIGHT"), key("KEYCODE_ENTER"),
        ),
    )

    @Test
    fun tooltip() = drive(
        "tooltip", "anchor0",
        listOf(
            hover("anchor0", HOVER_MS), hover("anchor1", HOVER_MS), mouseAway(HOVER_MS),
            hold("anchor0", 800, HOVER_MS), tap("anchor1"), key("KEYCODE_TAB"), key("KEYCODE_TAB"),
        ),
    )

    @Test
    fun longPress() = drive(
        "long_press", "target",
        listOf(hold("target", 800), tap("target"), hold("target", 300), hold("target", 1500, 2000)),
    )

    companion object {
        /** The wait after a step for the content to settle. */
        const val STEP_MS = 700L

        /** The wait after a hover, for a tooltip's delays. */
        const val HOVER_MS = 2500L

        /** The rows P-7 settles (probe-passes.md, P-7). */
        val ROWS = listOf(
            "K555", "K267", "K278", "K185", "K264", "K503", "K759", "K705", "backlog 2214", "backlog 2540", "MAT-13",
            "goal timings",
        )
    }
}
