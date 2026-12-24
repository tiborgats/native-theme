package dev.nativetheme.androidhost

import android.content.Context
import android.graphics.Bitmap
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.inputmethod.EditorInfo
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.node.RootForTest
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isPopup
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.fromHtml
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.TextUnitType
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ActivityScenario
import java.io.File
import kotlin.math.roundToInt
import org.junit.Rule
import org.junit.Test

/**
 * The specimen passes of the 0.8.5 probe plan, on Compose's test clock:
 * - [geometry] (P-4): every [SheetSpecimen] in each of its [SheetState]s, light
 *   and dark, each (specimen, scheme) in an activity of its own (a platform
 *   ripple host reused after a press draws nothing, see [CaptureTest]);
 *   hover is a mouse pointer injected through UiAutomation, a press a touch
 *   held [SETTLE_MS]; each part's box, fill, edges, edge profiles and text
 *   layout into specimens.toml, the PNGs beside it;
 * - [sheet] (the settings loop of P-1, P-2 and P-3): the same reads at rest;
 * - [decorations] (P-5): the underlines, the selection and the rich text;
 * - [shadows] (P-9): a Surface at each shadow elevation, and the menu, the
 *   dialog and the snackbar as drawn.
 */
class SpecimenTest {
    @get:Rule
    val rule = createEmptyComposeRule()

    private class Host(val activity: ComponentActivity, val content: MutableState<@Composable () -> Unit>)

    private inline fun <T> withHost(block: (Host) -> T): T {
        val content = mutableStateOf<@Composable () -> Unit>({})
        ActivityScenario.launch(ComponentActivity::class.java).use { scenario ->
            var launched: ComponentActivity? = null
            scenario.onActivity { activity ->
                launched = activity
                activity.setContent { Box(Modifier.windowInsetsPadding(WindowInsets.safeDrawing)) { content.value() } }
            }
            rule.waitForIdle()
            val activity = checkNotNull(launched) { "no activity" }
            return block(Host(activity, content))
        }
    }

    private fun Host.show(composable: @Composable () -> Unit) {
        rule.runOnIdle { content.value = composable }
        rule.waitForIdle()
    }

    /** The colour schemes a pass draws in: the baseline ones, or with `-e schemes dynamic` the device's dynamic ones. */
    private fun schemes(context: Context): List<Pair<String, ColorScheme>> =
        if (Probe.argument("schemes") == "dynamic") {
            listOf("dynamic_light" to dynamicLightColorScheme(context), "dynamic_dark" to dynamicDarkColorScheme(context))
        } else {
            listOf("light" to lightColorScheme(), "dark" to darkColorScheme())
        }

    @Test
    fun geometry() {
        val dir = Probe.dir("P-4")
        val text = StringBuilder()
        var header = false
        for (scheme in listOf("light", "dark")) {
            for (specimen in SheetSpecimen.entries) {
                withHost { host ->
                    if (!header) {
                        text.append(Probe.contextTable("P-4", host.activity, "compose-test", listOf("settle_ms" to SETTLE_MS)))
                        header = true
                    }
                    val colors = schemes(host.activity).first { it.first.endsWith(scheme) }.second
                    for (state in ORDER.filter { it in specimen.states }) {
                        val enabled = state != SheetState.Disabled
                        val selected = state == SheetState.Selected
                        host.show { SheetRoot(specimen, colors, enabled, selected) }
                        val target = targetCentre()
                        var downTime = 0L
                        when (state) {
                            SheetState.Hovered -> if (target != null) {
                                Probe.mouseMove(target.first, target.second)
                                Probe.mouseMove(target.first + 1f, target.second)
                            }
                            SheetState.Pressed -> if (target != null) {
                                downTime = android.os.SystemClock.uptimeMillis()
                                Probe.touch(MotionEvent.ACTION_DOWN, target.first, target.second, downTime)
                                rule.waitForIdle()
                                Thread.sleep(SETTLE_MS)
                            }
                            else -> {}
                        }
                        rule.waitForIdle()
                        text.append(record(host.activity, dir, specimen, state.name.lowercase(), scheme, target != null))
                        if (state == SheetState.Hovered) moveMouseAway(host.activity)
                        if (state == SheetState.Pressed && target != null) {
                            Probe.touch(MotionEvent.ACTION_CANCEL, target.first, target.second, downTime)
                        }
                        rule.waitForIdle()
                    }
                }
                File(dir, "specimens.toml").writeText(text.toString())
            }
        }
        File(dir, "specimens.toml").writeText(text.toString())
    }

    @Test
    fun sheet() {
        val pass = Probe.argument("pass") ?: "sheet"
        val dir = Probe.dir(pass, "sheet")
        val text = StringBuilder()
        withHost { host ->
            text.append(Probe.contextTable(pass, host.activity, "compose-test", listOf("schemes" to (Probe.argument("schemes") ?: "baseline"))))
            for ((scheme, colors) in schemes(host.activity)) {
                for (specimen in SheetSpecimen.entries) {
                    host.show { key(specimen, scheme) { SheetRoot(specimen, colors, enabled = true, selected = false) } }
                    text.append(record(host.activity, dir, specimen, "rest", scheme, targetCentre() != null))
                }
            }
            host.show {}
        }
        File(dir, "specimens.toml").writeText(text.toString())
    }

    private fun targetCentre(): Pair<Float, Float>? {
        val node = rule.onAllNodes(hasTestTag(PART_TARGET), useUnmergedTree = true).fetchSemanticsNodes().firstOrNull()
            ?: return null
        return node.positionOnScreen.x + node.size.width / 2f to node.positionOnScreen.y + node.size.height / 2f
    }

    private fun moveMouseAway(activity: ComponentActivity) {
        val bounds = activity.windowManager.currentWindowMetrics.bounds
        val x = bounds.right - 2f
        val y = bounds.bottom - 2f
        Probe.mouseMove(x, y)
        Probe.mouseMove(x, y, MotionEvent.ACTION_HOVER_EXIT)
    }

    /** One image a part's pixels are read from: the sheet, a popup or a dialog, with its origin on the screen. */
    private class Shot(val png: String, val bitmap: Bitmap, val root: RootForTest?, val left: Float, val top: Float)

    private fun shots(dir: File, base: String): List<Shot> {
        val sheet = rule.onNodeWithTag(SHEET_TAG)
        val sheetNode = sheet.fetchSemanticsNode()
        val list = mutableListOf(
            Shot(
                "$base.png",
                Probe.software(sheet.captureToImage().asAndroidBitmap()),
                sheetNode.root,
                sheetNode.positionOnScreen.x,
                sheetNode.positionOnScreen.y,
            )
        )
        for ((kind, matcher) in listOf("popup" to isPopup(), "dialog" to isDialog())) {
            val nodes = rule.onAllNodes(matcher).fetchSemanticsNodes()
            for (index in nodes.indices) {
                val bitmap = Probe.software(rule.onAllNodes(matcher)[index].captureToImage().asAndroidBitmap())
                val node = nodes[index]
                list.add(Shot("$base.$kind$index.png", bitmap, node.root, node.positionOnScreen.x, node.positionOnScreen.y))
            }
        }
        for (shot in list) Probe.savePng(shot.bitmap, File(dir, shot.png))
        return list
    }

    /** The name a node is recorded under: its part tag, or its text for an untagged text, or null. */
    private fun partName(node: SemanticsNode): String? {
        val tag = node.config.getOrNull(SemanticsProperties.TestTag)
        if (tag != null && tag.startsWith(PART_PREFIX)) return tag.removePrefix(PART_PREFIX)
        val texts = node.config.getOrNull(SemanticsProperties.Text) ?: return null
        return "text:" + texts.joinToString(" ") { it.text }
    }

    private fun textLayout(node: SemanticsNode): TextLayoutResult? {
        val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action ?: return null
        val results = mutableListOf<TextLayoutResult>()
        val ok = rule.runOnIdle { action(results) }
        return if (ok) results.firstOrNull() else null
    }

    private fun record(
        context: Context,
        dir: File,
        specimen: SheetSpecimen,
        state: String,
        scheme: String,
        hasTarget: Boolean,
    ): String {
        val dpi = context.resources.configuration.densityDpi
        val density = context.resources.displayMetrics.density
        val base = "${specimen.id}-$state-$scheme-$dpi"
        val shots = shots(dir, base)
        val rows = ROWS[specimen] ?: emptyList()
        val text = StringBuilder()
        val common = listOf("specimen" to specimen.id, "state" to state, "scheme" to scheme)
        for (shot in shots) {
            text.append(
                Toml.record(
                    common + listOf(
                        "part" to "image",
                        "property" to "size",
                        "png" to shot.png,
                        "px" to intArrayOf(shot.bitmap.width, shot.bitmap.height),
                        "screen_px" to floatArrayOf(shot.left, shot.top),
                        "has_target" to hasTarget,
                        "source" to "captureToImage",
                    )
                )
            )
        }
        val nodes = rule.onAllNodes(SemanticsMatcher("any node") { true }, useUnmergedTree = true).fetchSemanticsNodes()
        for (node in nodes) {
            val name = partName(node) ?: continue
            val shot = shots.firstOrNull { it.root === node.root } ?: continue
            val position = node.positionOnScreen
            val width = node.size.width
            val height = node.size.height
            val left = (position.x - shot.left).roundToInt()
            val top = (position.y - shot.top).roundToInt()
            val right = left + width
            val bottom = top + height
            val partRows = rows + (if (name.startsWith("text:") || name.endsWith("label") || name.endsWith("text")) listOf("K251") else emptyList())
            val part = common + listOf("part" to name, "png" to shot.png)
            text.append(
                Toml.record(
                    part + listOf(
                        "property" to "bounds",
                        "box_px" to intArrayOf(left, top, right, bottom),
                        "screen_px" to floatArrayOf(position.x, position.y, position.x + width, position.y + height),
                        "width_px" to width,
                        "height_px" to height,
                        "width_dp" to width / density,
                        "height_dp" to height / density,
                        "source" to "positionOnScreen, size",
                        "rows" to partRows,
                    )
                )
            )
            if (width <= 0 || height <= 0) continue
            val bitmap = shot.bitmap
            val cx = left + width / 2
            val cy = top + height / 2
            text.append(
                Toml.record(
                    part + listOf(
                        "property" to "fill",
                        "rgba" to Probe.pixel(bitmap, cx, cy),
                        "at_px" to intArrayOf(cx, cy),
                        "source" to "pixels",
                    )
                )
            )
            text.append(
                Toml.record(
                    part + listOf(
                        "property" to "edges",
                        "left" to Probe.pixel(bitmap, left, cy),
                        "left_at_px" to intArrayOf(left, cy),
                        "right" to Probe.pixel(bitmap, right - 1, cy),
                        "right_at_px" to intArrayOf(right - 1, cy),
                        "top" to Probe.pixel(bitmap, cx, top),
                        "top_at_px" to intArrayOf(cx, top),
                        "bottom" to Probe.pixel(bitmap, cx, bottom - 1),
                        "bottom_at_px" to intArrayOf(cx, bottom - 1),
                        "source" to "pixels",
                    )
                )
            )
            val columnBottom = if (height <= HAIRLINE_PX) bottom + 1 else top + 2
            text.append(
                Toml.record(
                    part + listOf(
                        "property" to "profile",
                        "column_x_px" to cx,
                        "column_from_y_px" to top - 2,
                        "column" to Probe.column(bitmap, cx, top - 2, columnBottom),
                        "row_y_px" to cy,
                        "row_from_x_px" to left - 2,
                        "row" to Probe.row(bitmap, cy, left - 2, left + 2),
                        "source" to "pixels",
                        "rows" to partRows,
                    )
                )
            )
            if (specimen == SheetSpecimen.Slider && name == "target") {
                text.append(
                    Toml.record(
                        part + listOf(
                            "property" to "track_row",
                            "row_y_px" to cy,
                            "row_from_x_px" to left,
                            "row" to Probe.row(bitmap, cy, left, right - 1),
                            "source" to "pixels",
                            "rows" to listOf("slider ticks"),
                        )
                    )
                )
            }
            val layout = textLayout(node)
            if (layout != null && layout.lineCount > 0) {
                val style = layout.layoutInput.style
                val fontSizePx = if (style.fontSize.type == TextUnitType.Sp) with(layout.layoutInput.density) { style.fontSize.toPx() } else null
                val ink = Probe.ink(bitmap, left, top, right, bottom)
                text.append(
                    Toml.record(
                        part + listOf(
                            "property" to "text_layout",
                            "text" to layout.layoutInput.text.text,
                            "width_px" to layout.size.width,
                            "height_px" to layout.size.height,
                            "line_count" to layout.lineCount,
                            "line_left_px" to layout.getLineLeft(0),
                            "line_right_px" to layout.getLineRight(0),
                            "line_top_px" to layout.getLineTop(0),
                            "line_bottom_px" to layout.getLineBottom(0),
                            "first_baseline_px" to layout.firstBaseline,
                            "last_baseline_px" to layout.lastBaseline,
                            "font_size_sp" to if (style.fontSize.type == TextUnitType.Sp) style.fontSize.value else null,
                            "font_size_px" to fontSizePx,
                            "ink_px" to ink,
                            "ink_source" to "pixels in box_px that differ from its top-left pixel",
                            "source" to "SemanticsActions.GetTextLayoutResult",
                            "rows" to partRows,
                        )
                    )
                )
            }
        }
        val anchor = nodes.firstOrNull { partName(it) == "anchor" || partName(it) == "target" }
        for (shot in shots.drop(1)) {
            val entries = common + listOf(
                "part" to "window",
                "property" to "position",
                "png" to shot.png,
                "screen_px" to floatArrayOf(shot.left, shot.top),
                "source" to "positionOnScreen of the popup or dialog root",
                "rows" to listOf("K558", "K412"),
            )
            val relative = if (anchor != null) {
                listOf(
                    "anchor_screen_px" to floatArrayOf(anchor.positionOnScreen.x, anchor.positionOnScreen.y),
                    "from_anchor_px" to floatArrayOf(shot.left - anchor.positionOnScreen.x, shot.top - anchor.positionOnScreen.y),
                    "from_anchor_dp" to floatArrayOf(
                        (shot.left - anchor.positionOnScreen.x) / density,
                        (shot.top - anchor.positionOnScreen.y) / density,
                    ),
                )
            } else emptyList()
            text.append(Toml.record(entries + relative))
        }
        return text.toString()
    }

    @Test
    fun decorations() {
        val dir = Probe.dir("P-5")
        val text = StringBuilder()
        withHost { host ->
            text.append(Probe.contextTable("P-5", host.activity, "compose-test", listOf("settle_ms" to SETTLE_MS)))
            val colors = lightColorScheme()
            fun field(initial: TextFieldValue) {
                host.show {
                    key(initial) {
                        var value by remember { mutableStateOf(initial) }
                        MaterialTheme(colorScheme = colors) {
                            Surface(Modifier.testTag(SHEET_TAG).padding(16.dp)) {
                                TextField(value = value, onValueChange = { value = it }, modifier = Modifier.width(320.dp).testTag(PART_TARGET))
                            }
                        }
                    }
                }
            }
            // The spelling mark: a misspelt word in a focused field.
            val misspelt = "Thes is a mispelled wrod"
            field(TextFieldValue(misspelt, selection = TextRange(misspelt.length)))
            val spellingFocus = focusTarget()
            text.append(
                decoration(host.activity, dir, "spelling", "focused", misspelt.indexOf("mispelled"), "mispelled".length, listOf("backlog 2502"), listOf("focus_requested" to spellingFocus))
            )
            // The composition underline: composing text set through the field's input connection.
            val plain = "Composing "
            field(TextFieldValue(plain, selection = TextRange(plain.length)))
            val composingFocus = focusTarget()
            val composing = rule.runOnIdle {
                runCatching {
                    val view = host.activity.window.decorView.findFocus()
                    val connection = view?.onCreateInputConnection(EditorInfo())
                    if (connection == null) "no input connection" else "setComposingText returned ${connection.setComposingText("text", 1)}"
                }.getOrElse { "error ${it.javaClass.simpleName}: ${it.message}" }
            }
            rule.waitForIdle()
            text.append(
                decoration(host.activity, dir, "composition", "composing", plain.length, "text".length, listOf("goal typography: composition underline"), listOf("input_connection" to composing, "focus_requested" to composingFocus))
            )
            // The selection highlight of a field.
            val selectedText = "Selected text in a field"
            field(TextFieldValue(selectedText, selection = TextRange(0, 8)))
            val selectionFocus = focusTarget()
            text.append(decoration(host.activity, dir, "field_selection", "focused", 0, 8, listOf("backlog 2318"), listOf("focus_requested" to selectionFocus)))
            // Rich text: a link, code, a list and a quote, at rest, pressed and focused.
            val html = AnnotatedString.fromHtml(
                "<p>A <a href=\"https://example.com\">link</a> and <code>code</code>.</p>" +
                    "<ul><li>Item one</li><li>Item two</li></ul><blockquote>A quote</blockquote>"
            )
            host.show {
                MaterialTheme(colorScheme = colors) {
                    Surface(Modifier.testTag(SHEET_TAG).padding(16.dp)) {
                        Text(html, Modifier.width(320.dp).testTag(PART_TARGET))
                    }
                }
            }
            val link = html.text.indexOf("link")
            text.append(decoration(host.activity, dir, "rich_text", "rest", link, 4, listOf("backlog 5481")))
            val linkPoint = rangeCentre(link, 4)
            if (linkPoint != null) {
                val down = android.os.SystemClock.uptimeMillis()
                Probe.touch(MotionEvent.ACTION_DOWN, linkPoint.first, linkPoint.second, down)
                rule.waitForIdle()
                Thread.sleep(SETTLE_MS)
                rule.waitForIdle()
                text.append(decoration(host.activity, dir, "rich_text", "link_pressed", link, 4, listOf("backlog 5481")))
                Probe.touch(MotionEvent.ACTION_CANCEL, linkPoint.first, linkPoint.second, down)
                rule.waitForIdle()
            }
            Probe.instrumentation.sendKeyDownUpSync(KeyEvent.KEYCODE_TAB)
            rule.waitForIdle()
            text.append(decoration(host.activity, dir, "rich_text", "link_tab_focused", link, 4, listOf("backlog 5481")))
            // A selection in a SelectionContainer, made by a long press on its first word.
            val selectable = "Selectable text in a selection container"
            host.show {
                MaterialTheme(colorScheme = colors) {
                    Surface(Modifier.testTag(SHEET_TAG).padding(16.dp)) {
                        SelectionContainer { Text(selectable, Modifier.width(320.dp).testTag(PART_TARGET)) }
                    }
                }
            }
            rule.onNodeWithTag(PART_TARGET, useUnmergedTree = true).performTouchInput { longClick(percentOffset(0.05f, 0.5f)) }
            rule.waitForIdle()
            text.append(decoration(host.activity, dir, "selection_container", "long_pressed", 0, "Selectable".length, listOf("backlog 2318")))
            // Find highlight: Compose has none to show; nothing is drawn for it here.
            host.show {}
        }
        File(dir, "decorations.toml").writeText(text.toString())
    }

    /** Asks the target, or the first node under it that can take the focus, for the focus; true when one was asked. */
    private fun focusTarget(): Boolean {
        val focusable = SemanticsMatcher.keyIsDefined(SemanticsActions.RequestFocus)
        val node = rule.onAllNodes(focusable and (hasTestTag(PART_TARGET) or hasAnyAncestor(hasTestTag(PART_TARGET))), useUnmergedTree = true)
            .fetchSemanticsNodes().firstOrNull() ?: return false
        val asked = rule.runOnIdle { node.config.getOrNull(SemanticsActions.RequestFocus)?.action?.invoke() ?: false }
        rule.waitForIdle()
        return asked
    }

    /** The screen point at the middle of characters [start] to [start] + [length] of the target's text, or null. */
    private fun rangeCentre(start: Int, length: Int): Pair<Float, Float>? {
        val node = rule.onNodeWithTag(PART_TARGET, useUnmergedTree = true).fetchSemanticsNode()
        val layout = textLayout(node) ?: return null
        if (start < 0 || start + length > layout.layoutInput.text.length || length <= 0) return null
        val first = layout.getBoundingBox(start)
        val last = layout.getBoundingBox(start + length - 1)
        return node.positionOnScreen.x + (first.left + last.right) / 2f to node.positionOnScreen.y + (first.top + first.bottom) / 2f
    }

    /**
     * The PNG of the target and, for characters [start] to [start] + [length]
     * of its text: their boxes, the column of pixels through their middle
     * from the line's top to 8 px under its bottom, and the rows from the
     * baseline to 6 px under it across them.
     */
    private fun decoration(
        context: Context,
        dir: File,
        case: String,
        state: String,
        start: Int,
        length: Int,
        rows: List<String>,
        extra: List<Pair<String, Any?>> = emptyList(),
    ): String {
        val sheet = rule.onNodeWithTag(SHEET_TAG)
        val sheetNode = sheet.fetchSemanticsNode()
        val bitmap = Probe.software(sheet.captureToImage().asAndroidBitmap())
        val png = "decorations-$case-$state.png"
        Probe.savePng(bitmap, File(dir, png))
        val node = rule.onNodeWithTag(PART_TARGET, useUnmergedTree = true).fetchSemanticsNode()
        val layout = textLayout(node)
        val entries = mutableListOf<Pair<String, Any?>>(
            "specimen" to case,
            "state" to state,
            "png" to png,
            "density_dpi" to context.resources.configuration.densityDpi,
            "rows" to rows,
        )
        entries.addAll(extra)
        val dx = node.positionOnScreen.x - sheetNode.positionOnScreen.x
        val dy = node.positionOnScreen.y - sheetNode.positionOnScreen.y
        val editable = node.config.getOrNull(SemanticsProperties.EditableText)
        val selection = node.config.getOrNull(SemanticsProperties.TextSelectionRange)
        entries.add("text" to (editable?.text ?: layout?.layoutInput?.text?.text))
        if (selection != null) entries.add("selection" to intArrayOf(selection.start, selection.end))
        if (layout != null && start >= 0 && length > 0 && start + length <= layout.layoutInput.text.length) {
            val first = layout.getBoundingBox(start)
            val last = layout.getBoundingBox(start + length - 1)
            val line = layout.getLineForOffset(start)
            val left = (dx + first.left).roundToInt()
            val right = (dx + last.right).roundToInt()
            val lineTop = (dy + layout.getLineTop(line)).roundToInt()
            val lineBottom = (dy + layout.getLineBottom(line)).roundToInt()
            val baseline = (dy + layout.getLineBaseline(line)).roundToInt()
            val middle = (left + right) / 2
            entries.addAll(
                listOf(
                    "range" to intArrayOf(start, start + length),
                    "range_box_px" to intArrayOf(left, lineTop, right, lineBottom),
                    "baseline_y_px" to baseline,
                    "column_x_px" to middle,
                    "column_from_y_px" to lineTop,
                    "column" to Probe.column(bitmap, middle, lineTop, lineBottom + 8),
                )
            )
            for (offset in 0..6) {
                entries.add("row_baseline_plus_$offset" to Probe.row(bitmap, baseline + offset, left, right - 1))
            }
            entries.add("source" to "SemanticsActions.GetTextLayoutResult, pixels")
        } else {
            entries.add("source" to "pixels (no text layout for the range)")
        }
        return Toml.record(entries)
    }

    @Test
    fun shadows() {
        val dir = Probe.dir("P-9")
        val text = StringBuilder()
        withHost { host ->
            val density = host.activity.resources.displayMetrics.density
            val colors = lightColorScheme()
            text.append(Probe.contextTable("P-9", host.activity, "compose-test", listOf("profile_outside_px" to SHADOW_REACH_PX)))
            for (placement in listOf("top", "bottom")) {
                for ((ground, groundColor) in listOf("surface" to colors.surface, "white" to Color.White, "black" to Color.Black)) {
                    for (elevation in ELEVATIONS_DP) {
                        host.show {
                            MaterialTheme(colorScheme = colors) {
                                Box(Modifier.fillMaxSize().background(groundColor).testTag(SHEET_TAG)) {
                                    Surface(
                                        Modifier.align(if (placement == "top") Alignment.TopCenter else Alignment.BottomCenter)
                                            .padding(vertical = 48.dp)
                                            .size(120.dp, 80.dp)
                                            .testTag(PART_TARGET),
                                        shadowElevation = elevation.dp,
                                    ) {}
                                }
                            }
                        }
                        val sheetNode = rule.onNodeWithTag(SHEET_TAG).fetchSemanticsNode()
                        val bitmap = Probe.software(rule.onNodeWithTag(SHEET_TAG).captureToImage().asAndroidBitmap())
                        val node = rule.onNodeWithTag(PART_TARGET).fetchSemanticsNode()
                        val left = (node.positionOnScreen.x - sheetNode.positionOnScreen.x).roundToInt()
                        val top = (node.positionOnScreen.y - sheetNode.positionOnScreen.y).roundToInt()
                        val name = "shadow-$placement-$ground-${elevation}dp"
                        text.append(
                            shadow(dir, bitmap, name, left, top, node.size.width, node.size.height, density) +
                                Toml.record(
                                    listOf(
                                        "specimen" to name,
                                        "part" to "surface",
                                        "property" to "setting",
                                        "placement" to placement,
                                        "ground" to ground,
                                        "ground_rgba" to Probe.pixel(bitmap, 0, if (placement == "top") bitmap.height - 1 else 0),
                                        "shadow_elevation_dp" to elevation,
                                        "rows" to listOf("goal elevations"),
                                    )
                                )
                        )
                    }
                }
            }
            // The menu, the dialog and the snackbar as drawn, from the screen (their shadows fall outside their windows).
            for (case in listOf("menu", "dialog", "snackbar")) {
                host.show {
                    MaterialTheme(colorScheme = colors) {
                        Box(Modifier.fillMaxSize().background(colors.surface).testTag(SHEET_TAG)) {
                            Column(Modifier.padding(top = 200.dp, start = 32.dp)) {
                                when (case) {
                                    "menu" -> Box {
                                        Text("Anchor")
                                        DropdownMenu(expanded = true, onDismissRequest = {}, modifier = Modifier.testTag(PART_TARGET)) {
                                            DropdownMenuItem(text = { Text("Item one") }, onClick = {})
                                            DropdownMenuItem(text = { Text("Item two") }, onClick = {})
                                        }
                                    }
                                    "dialog" -> androidx.compose.material3.AlertDialog(
                                        onDismissRequest = {},
                                        confirmButton = { androidx.compose.material3.TextButton(onClick = {}) { Text("Confirm") } },
                                        modifier = Modifier.testTag(PART_TARGET),
                                        title = { Text("Title") },
                                        text = { Text("Supporting text.") },
                                    )
                                    else -> androidx.compose.material3.Snackbar(Modifier.width(280.dp).testTag(PART_TARGET)) { Text("Message") }
                                }
                            }
                        }
                    }
                }
                Thread.sleep(SETTLE_MS)
                rule.waitForIdle()
                val node = rule.onNodeWithTag(PART_TARGET, useUnmergedTree = true).fetchSemanticsNode()
                val screen = Probe.screenshot()
                if (screen == null) {
                    text.append(Toml.record(listOf("specimen" to "shadow-$case", "property" to "screenshot", "error" to "takeScreenshot returned null")))
                } else {
                    val left = node.positionOnScreen.x.roundToInt()
                    val top = node.positionOnScreen.y.roundToInt()
                    val reach = SHADOW_REACH_PX + 8
                    val crop = Probe.crop(screen, left - reach, top - reach, left + node.size.width + reach, top + node.size.height + reach)
                    if (crop != null) {
                        val ox = (left - reach).coerceAtLeast(0)
                        val oy = (top - reach).coerceAtLeast(0)
                        text.append(shadow(dir, crop, "shadow-$case", left - ox, top - oy, node.size.width, node.size.height, density))
                    }
                }
            }
            host.show {}
        }
        File(dir, "shadows.toml").writeText(text.toString())
    }

    /** The PNG of a shadow case and the profiles through each edge's middle, from [SHADOW_REACH_PX] outside to 4 px inside. */
    private fun shadow(dir: File, bitmap: Bitmap, name: String, left: Int, top: Int, width: Int, height: Int, density: Float): String {
        val reach = SHADOW_REACH_PX
        val crop = Probe.crop(bitmap, left - reach - 8, top - reach - 8, left + width + reach + 8, top + height + reach + 8)
        val png = "$name.png"
        if (crop != null) Probe.savePng(crop, File(dir, png))
        val right = left + width - 1
        val bottom = top + height - 1
        val cx = left + width / 2
        val cy = top + height / 2
        return Toml.record(
            listOf(
                "specimen" to name,
                "part" to "surface",
                "property" to "shadow_profiles",
                "png" to png,
                "box_px" to intArrayOf(left, top, left + width, top + height),
                "png_origin_px" to intArrayOf((left - reach - 8).coerceAtLeast(0), (top - reach - 8).coerceAtLeast(0)),
                "width_dp" to width / density,
                "height_dp" to height / density,
                "left_from_x_px" to left - reach,
                "left" to Probe.row(bitmap, cy, left - reach, left + 4),
                "right_from_x_px" to right - 4,
                "right" to Probe.row(bitmap, cy, right - 4, right + reach),
                "top_from_y_px" to top - reach,
                "top" to Probe.column(bitmap, cx, top - reach, top + 4),
                "bottom_from_y_px" to bottom - 4,
                "bottom" to Probe.column(bitmap, cx, bottom - 4, bottom + reach),
                "source" to "pixels",
                "rows" to listOf("goal elevations", "MAT-4"),
            )
        )
    }

    companion object {
        const val SETTLE_MS = 1500L

        /** A part this many px tall or less gets the column through all of it (a hairline, K252). */
        const val HAIRLINE_PX = 4

        /** How far outside an edge a shadow profile reaches, in px (P-9: 32 px). */
        const val SHADOW_REACH_PX = 32

        /** The shadow elevations P-9 draws, in dp: F080's token.elevation levels 0 to 5. */
        val ELEVATIONS_DP = listOf(0, 1, 3, 6, 8, 12)

        /** The order a specimen's states are drawn in one activity: the press last (see the class comment). */
        val ORDER = listOf(SheetState.Rest, SheetState.Disabled, SheetState.Selected, SheetState.Hovered, SheetState.Pressed)

        /** The rows each specimen's reads bear on (probe-passes.md, P-4). */
        val ROWS = mapOf(
            SheetSpecimen.ListOneLine to listOf("MAT-31"),
            SheetSpecimen.ListTwoLine to listOf("MAT-31"),
            SheetSpecimen.ListThreeLine to listOf("MAT-31"),
            SheetSpecimen.ListStatic to listOf("MAT-31"),
            SheetSpecimen.Menu to listOf("K181", "K558"),
            SheetSpecimen.ExposedOpen to listOf("K558"),
            SheetSpecimen.ChipInput to listOf("MAT-41"),
            SheetSpecimen.ChipInputAvatar to listOf("MAT-41"),
            SheetSpecimen.DatePicker to listOf("K334"),
            SheetSpecimen.Dialog to listOf("K412"),
            SheetSpecimen.Divider to listOf("K252"),
            SheetSpecimen.CardOutlined to listOf("K252"),
            SheetSpecimen.ButtonFilled to listOf("exceptions 510"),
            SheetSpecimen.Slider to listOf("slider ticks"),
            SheetSpecimen.TooltipPlain to listOf("K558"),
            SheetSpecimen.TooltipRich to listOf("K558"),
        )
    }
}
