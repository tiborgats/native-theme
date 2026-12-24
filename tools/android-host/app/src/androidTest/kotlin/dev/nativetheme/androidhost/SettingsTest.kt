package dev.nativetheme.androidhost

import android.graphics.Bitmap
import android.os.SystemClock
import android.view.KeyEvent
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.Typography
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.isPopup
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnitType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.test.core.app.ActivityScenario
import java.io.File
import kotlin.math.abs
import kotlin.math.roundToInt
import org.junit.Rule
import org.junit.Test

/**
 * The settings passes of the 0.8.5 probe plan, run by run.sh once per
 * setting (its variant, named by `-e variant`), on Compose's test clock:
 * - [colors] (P-1): the dynamic colour schemes Compose builds from the
 *   device, every android.R.color.system_* colour, UiModeManager's contrast;
 * - [text] (P-2): each type-scale role's text layout at the font scale and
 *   density set, and a 4x crop of its first glyph;
 * - [direction] (P-3): the arrows drawn with and without autoMirror, their
 *   row's first arrow placed against a left-to-right reference (the test
 *   fails when the layout did not follow run.sh's `expect_direction`), and
 *   each sheet specimen's controls walked by the Tab key, a crop round each
 *   focused one.
 */
class SettingsTest {
    @get:Rule
    val rule = createEmptyComposeRule()

    private inline fun <T> withActivity(content: MutableState<@Composable () -> Unit>, block: (ComponentActivity) -> T): T {
        ActivityScenario.launch(ComponentActivity::class.java).use { scenario ->
            var launched: ComponentActivity? = null
            scenario.onActivity { activity ->
                launched = activity
                activity.setContent { Box(Modifier.windowInsetsPadding(WindowInsets.safeDrawing)) { content.value() } }
            }
            rule.waitForIdle()
            return block(checkNotNull(launched) { "no activity" })
        }
    }

    private fun MutableState<@Composable () -> Unit>.show(composable: @Composable () -> Unit) {
        rule.runOnIdle { value = composable }
        rule.waitForIdle()
    }

    @Test
    fun colors() {
        val dir = Probe.dir("P-1")
        val content = mutableStateOf<@Composable () -> Unit>({})
        val text = StringBuilder()
        withActivity(content) { activity ->
            text.append(Probe.contextTable("P-1", activity, "none"))
            for ((scheme, colors) in listOf(
                "dynamic_light" to dynamicLightColorScheme(activity),
                "dynamic_dark" to dynamicDarkColorScheme(activity),
            )) {
                for ((role, color) in roles(colors)) {
                    text.append(
                        Toml.record(
                            listOf(
                                "scheme" to scheme,
                                "role" to role,
                                "property" to "color",
                                "rgba" to Probe.rgba(color.toArgb()),
                                "source" to "${if (scheme == "dynamic_light") "dynamicLightColorScheme" else "dynamicDarkColorScheme"}(context)",
                                "rows" to listOf("MAT-1", "backlog 5464"),
                            )
                        )
                    )
                }
            }
            val fields = android.R.color::class.java.fields.filter { it.name.startsWith("system_") }.sortedBy { it.name }
            for (field in fields) {
                val entry = runCatching { Probe.rgba(activity.getColor(field.getInt(null))) }
                text.append(
                    Toml.record(
                        listOf(
                            "role" to field.name,
                            "property" to "system_color",
                            "rgba" to entry.getOrNull(),
                            "error" to entry.exceptionOrNull()?.let { "${it.javaClass.simpleName}: ${it.message}" },
                            "source" to "Context.getColor(android.R.color.${field.name})",
                            "rows" to listOf("MAT-1", "backlog 5464"),
                        )
                    )
                )
            }
        }
        File(dir, "colors.toml").writeText(text.toString())
    }

    private fun roles(c: ColorScheme): List<Pair<String, Color>> = listOf(
        "primary" to c.primary, "on_primary" to c.onPrimary,
        "primary_container" to c.primaryContainer, "on_primary_container" to c.onPrimaryContainer,
        "inverse_primary" to c.inversePrimary,
        "secondary" to c.secondary, "on_secondary" to c.onSecondary,
        "secondary_container" to c.secondaryContainer, "on_secondary_container" to c.onSecondaryContainer,
        "tertiary" to c.tertiary, "on_tertiary" to c.onTertiary,
        "tertiary_container" to c.tertiaryContainer, "on_tertiary_container" to c.onTertiaryContainer,
        "background" to c.background, "on_background" to c.onBackground,
        "surface" to c.surface, "on_surface" to c.onSurface,
        "surface_variant" to c.surfaceVariant, "on_surface_variant" to c.onSurfaceVariant,
        "surface_tint" to c.surfaceTint, "inverse_surface" to c.inverseSurface, "inverse_on_surface" to c.inverseOnSurface,
        "error" to c.error, "on_error" to c.onError,
        "error_container" to c.errorContainer, "on_error_container" to c.onErrorContainer,
        "outline" to c.outline, "outline_variant" to c.outlineVariant, "scrim" to c.scrim,
        "surface_bright" to c.surfaceBright, "surface_dim" to c.surfaceDim,
        "surface_container" to c.surfaceContainer, "surface_container_high" to c.surfaceContainerHigh,
        "surface_container_highest" to c.surfaceContainerHighest, "surface_container_low" to c.surfaceContainerLow,
        "surface_container_lowest" to c.surfaceContainerLowest,
        "primary_fixed" to c.primaryFixed, "primary_fixed_dim" to c.primaryFixedDim,
        "on_primary_fixed" to c.onPrimaryFixed, "on_primary_fixed_variant" to c.onPrimaryFixedVariant,
        "secondary_fixed" to c.secondaryFixed, "secondary_fixed_dim" to c.secondaryFixedDim,
        "on_secondary_fixed" to c.onSecondaryFixed, "on_secondary_fixed_variant" to c.onSecondaryFixedVariant,
        "tertiary_fixed" to c.tertiaryFixed, "tertiary_fixed_dim" to c.tertiaryFixedDim,
        "on_tertiary_fixed" to c.onTertiaryFixed, "on_tertiary_fixed_variant" to c.onTertiaryFixedVariant,
    )

    private fun typeRoles(t: Typography): List<Pair<String, TextStyle>> = listOf(
        "display_large" to t.displayLarge, "display_medium" to t.displayMedium, "display_small" to t.displaySmall,
        "headline_large" to t.headlineLarge, "headline_medium" to t.headlineMedium, "headline_small" to t.headlineSmall,
        "title_large" to t.titleLarge, "title_medium" to t.titleMedium, "title_small" to t.titleSmall,
        "body_large" to t.bodyLarge, "body_medium" to t.bodyMedium, "body_small" to t.bodySmall,
        "label_large" to t.labelLarge, "label_medium" to t.labelMedium, "label_small" to t.labelSmall,
        "fixed_14sp" to TextStyle(fontSize = 14.sp),
    )

    @Test
    fun text() {
        val dir = Probe.dir("P-2")
        val content = mutableStateOf<@Composable () -> Unit>({})
        val text = StringBuilder()
        withActivity(content) { activity ->
            text.append(Probe.contextTable("P-2", activity, "compose-test"))
            val dpi = activity.resources.configuration.densityDpi
            for ((role, style) in typeRoles(Typography())) {
                var layout: TextLayoutResult? = null
                var fontScale = Float.NaN
                var density = Float.NaN
                content.show {
                    key(role) {
                        fontScale = LocalDensity.current.fontScale
                        density = LocalDensity.current.density
                        MaterialTheme(colorScheme = lightColorScheme()) {
                            Surface(Modifier.testTag(SHEET_TAG)) {
                                Text(SAMPLE, Modifier.padding(8.dp).testTag(PART_TARGET), style = style, onTextLayout = { layout = it })
                            }
                        }
                    }
                }
                val result = layout
                val sheetNode = rule.onNodeWithTag(SHEET_TAG).fetchSemanticsNode()
                val node = rule.onNodeWithTag(PART_TARGET, useUnmergedTree = true).fetchSemanticsNode()
                val bitmap = Probe.software(rule.onNodeWithTag(SHEET_TAG).captureToImage().asAndroidBitmap())
                val entries = mutableListOf<Pair<String, Any?>>(
                    "specimen" to "type_scale",
                    "role" to role,
                    "property" to "text_layout",
                    "text" to SAMPLE,
                    "local_density_font_scale" to fontScale,
                    "local_density" to density,
                    "style_font_size_sp" to if (style.fontSize.type == TextUnitType.Sp) style.fontSize.value else null,
                    "style_line_height_sp" to if (style.lineHeight.type == TextUnitType.Sp) style.lineHeight.value else null,
                    "style_letter_spacing_sp" to if (style.letterSpacing.type == TextUnitType.Sp) style.letterSpacing.value else null,
                    "style_font_weight" to style.fontWeight?.weight,
                    "rows" to listOf("goal context: text scale", "goal typography", "backlog 5923"),
                )
                if (result != null && result.lineCount > 0) {
                    val resolved = result.layoutInput.style
                    with(result.layoutInput.density) {
                        entries.add("font_size_px" to if (resolved.fontSize.type == TextUnitType.Sp) resolved.fontSize.toPx() else null)
                        entries.add("line_height_px_style" to if (resolved.lineHeight.type == TextUnitType.Sp) resolved.lineHeight.toPx() else null)
                    }
                    entries.addAll(
                        listOf(
                            "width_px" to result.size.width,
                            "height_px" to result.size.height,
                            "first_baseline_px" to result.firstBaseline,
                            "last_baseline_px" to result.lastBaseline,
                            "line_count" to result.lineCount,
                            "line_top_px" to result.getLineTop(0),
                            "line_bottom_px" to result.getLineBottom(0),
                            "line_height_px" to result.getLineBottom(0) - result.getLineTop(0),
                            "line_right_px" to result.getLineRight(0),
                            "source" to "onTextLayout, TextUnit.toPx",
                        )
                    )
                    val box = result.getBoundingBox(0)
                    val ox = node.positionOnScreen.x - sheetNode.positionOnScreen.x
                    val oy = node.positionOnScreen.y - sheetNode.positionOnScreen.y
                    val left = (ox + box.left).roundToInt() - 1
                    val top = (oy + box.top).roundToInt() - 1
                    val right = (ox + box.right).roundToInt() + 1
                    val bottom = (oy + box.bottom).roundToInt() + 1
                    val glyph = Probe.crop(bitmap, left, top, right, bottom)
                    if (glyph != null) {
                        val zoomed = Bitmap.createScaledBitmap(glyph, glyph.width * GLYPH_ZOOM, glyph.height * GLYPH_ZOOM, false)
                        val png = "glyph-$role-$dpi.png"
                        Probe.savePng(zoomed, File(dir, png))
                        entries.add("glyph_png" to png)
                        entries.add("glyph_box_px" to intArrayOf(left, top, right, bottom))
                        entries.add("glyph_zoom" to GLYPH_ZOOM)
                    }
                } else {
                    entries.add("error" to "no text layout")
                }
                text.append(Toml.record(entries))
            }
            content.show {}
        }
        File(dir, "text-scale.toml").writeText(text.toString())
    }

    @Test
    fun direction() {
        val dir = Probe.dir("P-3")
        val content = mutableStateOf<@Composable () -> Unit>({})
        val rtl = StringBuilder()
        val focus = StringBuilder()
        // run.sh's expectation for the variant: ltr or rtl.
        val expectedDirection = Probe.argument("expect_direction") ?: "not passed"
        var mirrorFailure: String? = null
        withActivity(content) { activity ->
            rtl.append(Probe.contextTable("P-3", activity, "compose-test"))
            focus.append(Probe.contextTable("P-3", activity, "compose-test", listOf("tab_presses" to TAB_PRESSES, "crop_margin_px" to FOCUS_MARGIN_PX)))
            val colors = lightColorScheme()
            // The reference: the arrows under an explicit left-to-right direction.
            content.show {
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
                    SheetRoot(SheetSpecimen.Arrows, colors, enabled = true, selected = false)
                }
            }
            val ltrBox = sheetBox(MIRROR_PART)
            val ltrSheetWidth = rule.onNodeWithTag(SHEET_TAG).fetchSemanticsNode().size.width
            var direction: LayoutDirection? = null
            content.show {
                direction = LocalLayoutDirection.current
                SheetRoot(SheetSpecimen.Arrows, colors, enabled = true, selected = false)
            }
            val box = sheetBox(MIRROR_PART)
            val sheetWidth = rule.onNodeWithTag(SHEET_TAG).fetchSemanticsNode().size.width
            // Mirrored: the part's left edge where the reference's right edge is, counted from the other side.
            val mirroredLeft = ltrSheetWidth - ltrBox[2]
            val mirrored = sheetWidth == ltrSheetWidth && abs(box[0] - mirroredLeft) <= 1 && box[0] != ltrBox[0]
            val unchanged = sheetWidth == ltrSheetWidth && box[0] == ltrBox[0]
            val drawn = direction?.name?.lowercase()
            val passed = when (expectedDirection) {
                "rtl" -> mirrored && drawn == "rtl"
                "ltr" -> unchanged && drawn == "ltr"
                else -> false
            }
            mirrorFailure = if (passed) null else
                "P-3 ${Probe.variant}: expected $expectedDirection, the composition drew $drawn; $MIRROR_PART at " +
                    "left ${box[0]} px of a $sheetWidth px sheet, the left-to-right reference at ${ltrBox[0]} of $ltrSheetWidth " +
                    "(mirrored would be $mirroredLeft)"
            rtl.append(
                Toml.record(
                    listOf(
                        "specimen" to "icons.arrows",
                        "part" to MIRROR_PART,
                        "property" to "mirror_check",
                        "expected_direction" to expectedDirection,
                        "layout_direction" to drawn,
                        "box_px" to box,
                        "sheet_width_px" to sheetWidth,
                        "ltr_reference_box_px" to ltrBox,
                        "ltr_reference_sheet_width_px" to ltrSheetWidth,
                        "mirrored_left_px" to mirroredLeft,
                        "mirrored" to mirrored,
                        "passed" to passed,
                        "source" to "semantics positions, the reference drawn under LocalLayoutDirection Ltr; boxes relative to the sheet",
                        "rows" to listOf("MAT-50", "goal context: right to left"),
                    )
                )
            )
            val sheetNode = rule.onNodeWithTag(SHEET_TAG).fetchSemanticsNode()
            val bitmap = Probe.software(rule.onNodeWithTag(SHEET_TAG).captureToImage().asAndroidBitmap())
            Probe.savePng(bitmap, File(dir, "arrows.png"))
            for (part in listOf("arrow_auto_mirrored", "arrow_fixed")) {
                val node = rule.onNodeWithTag(PART_PREFIX + part, useUnmergedTree = true).fetchSemanticsNode()
                val left = (node.positionOnScreen.x - sheetNode.positionOnScreen.x).roundToInt()
                val top = (node.positionOnScreen.y - sheetNode.positionOnScreen.y).roundToInt()
                val right = left + node.size.width
                val bottom = top + node.size.height
                val cy = top + node.size.height / 2
                rtl.append(
                    Toml.record(
                        listOf(
                            "specimen" to "icons.arrows",
                            "part" to part,
                            "property" to "drawn",
                            "png" to "arrows.png",
                            "layout_direction" to direction?.name?.lowercase(),
                            "box_px" to intArrayOf(left, top, right, bottom),
                            "ink_px" to Probe.ink(bitmap, left, top, right, bottom),
                            "middle_row" to Probe.row(bitmap, cy, left, right - 1),
                            "source" to "pixels: the arrow points to the start side when drawn as built",
                            "rows" to listOf("goal context: right to left"),
                        )
                    )
                )
            }
            for (specimen in SheetSpecimen.entries) {
                content.show { key(specimen) { SheetRoot(specimen, colors, enabled = true, selected = false) } }
                val windowReady = awaitFocusedWindow(activity)
                val seen = mutableListOf<String>()
                for (press in 1..TAB_PRESSES) {
                    Probe.instrumentation.sendKeyDownUpSync(KeyEvent.KEYCODE_TAB)
                    rule.waitForIdle()
                    val node = rule.onAllNodes(isFocused(), useUnmergedTree = true).fetchSemanticsNodes().firstOrNull()
                    val entries = mutableListOf<Pair<String, Any?>>(
                        "specimen" to specimen.id,
                        "press" to press,
                        "property" to "focused",
                        "window_focus_ready" to windowReady,
                        "rows" to listOf("MAT-5", "goal context: right to left"),
                    )
                    if (node == null) {
                        entries.add("focused" to "none")
                        focus.append(Toml.record(entries))
                        continue
                    }
                    val tag = node.config.getOrNull(SemanticsProperties.TestTag)
                    val role = node.config.getOrNull(SemanticsProperties.Role)?.toString()
                    val label = node.config.getOrNull(SemanticsProperties.Text)?.joinToString(" ") { it.text }
                        ?: node.config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString(" ")
                    val inPopup = rule.onAllNodes(isPopup()).fetchSemanticsNodes().any { it.root === node.root }
                    entries.addAll(
                        listOf(
                            "focused" to (tag ?: label ?: "node ${node.id}"),
                            "tag" to tag,
                            "role" to role,
                            "label" to label,
                            "in_popup" to inPopup,
                            "screen_px" to floatArrayOf(
                                node.positionOnScreen.x,
                                node.positionOnScreen.y,
                                node.positionOnScreen.x + node.size.width,
                                node.positionOnScreen.y + node.size.height,
                            ),
                        )
                    )
                    run {
                        val left = node.positionOnScreen.x.roundToInt() - FOCUS_MARGIN_PX
                        val top = node.positionOnScreen.y.roundToInt() - FOCUS_MARGIN_PX
                        val crop = Probe.stableCrop(left, top, left + node.size.width + 2 * FOCUS_MARGIN_PX, top + node.size.height + 2 * FOCUS_MARGIN_PX)
                        if (crop != null) {
                            val png = "focus-${specimen.id}-$press.png"
                            Probe.savePng(crop, File(dir, png))
                            entries.add("png" to png)
                            entries.add("png_origin_screen_px" to intArrayOf(left.coerceAtLeast(0), top.coerceAtLeast(0)))
                            entries.add("source" to "isFocused (semantics), UiAutomation screenshots until two in a row agree")
                        }
                    }
                    val key = "${node.id} ${node.positionOnScreen}"
                    entries.add("repeat" to (key in seen))
                    seen.add(key)
                    focus.append(Toml.record(entries))
                }
            }
            content.show {}
        }
        File(dir, "rtl.toml").writeText(rtl.toString())
        File(dir, "focus.toml").writeText(focus.toString())
        // After the files are written: the pass fails when the layout did not follow the direction expected.
        mirrorFailure?.let { throw AssertionError(it) }
    }

    /** The box [left, top, right, bottom) of the sheet part [part] in px, relative to the sheet. */
    private fun sheetBox(part: String): IntArray {
        val sheet = rule.onNodeWithTag(SHEET_TAG).fetchSemanticsNode()
        val node = rule.onNodeWithTag(PART_PREFIX + part, useUnmergedTree = true).fetchSemanticsNode()
        val left = (node.positionOnScreen.x - sheet.positionOnScreen.x).roundToInt()
        val top = (node.positionOnScreen.y - sheet.positionOnScreen.y).roundToInt()
        return intArrayOf(left, top, left + node.size.width, top + node.size.height)
    }

    /**
     * Waits up to 5 s for the window the Tab key goes to to have the focus: a
     * dialog specimen's window when the sheet shows one (the activity's
     * window then loses it), the activity's otherwise (a closed dialog gives
     * it back on the window manager's clock, and a Tab sent before is lost).
     * True when it came.
     */
    private fun awaitFocusedWindow(activity: ComponentActivity): Boolean {
        val dialog = rule.onAllNodes(isDialog()).fetchSemanticsNodes().isNotEmpty()
        val until = SystemClock.uptimeMillis() + 5_000
        while (SystemClock.uptimeMillis() < until) {
            var focused = false
            Probe.instrumentation.runOnMainSync { focused = activity.hasWindowFocus() }
            if (focused != dialog) return true
            Thread.sleep(50)
        }
        return false
    }

    companion object {
        const val SAMPLE = "Hamburgefonstiv"
        const val GLYPH_ZOOM = 4

        /** Tab presses per sheet specimen in [direction]. */
        const val TAB_PRESSES = 6

        /** The crop round a focused control reaches this many px past it on each side (P-3: 8 px wider). */
        const val FOCUS_MARGIN_PX = 4

        /** The part whose position P-3 compares with its left-to-right reference: the first of the arrows' row. */
        const val MIRROR_PART = "arrow_auto_mirrored"
    }
}
