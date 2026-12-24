package dev.nativetheme.androidhost

import android.animation.ValueAnimator
import android.app.UiModeManager
import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import android.util.LayoutDirection
import android.view.InputDevice
import android.view.MotionEvent
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.util.Locale

/**
 * What the 0.8.5 probe passes share: the instrumentation arguments run.sh
 * passes (`image`, `pass`, `variant`, `schemes`), shell reads, the output
 * folder files/measure/<pass>/<variant>/, the `[context]` table every TOML
 * fragment starts with, `[[value]]` tables, colours as #rrggbbaa, and input
 * injected through UiAutomation.
 */
object Probe {
    val instrumentation get() = InstrumentationRegistry.getInstrumentation()

    fun argument(name: String): String? = InstrumentationRegistry.getArguments().getString(name)

    val variant: String get() = argument("variant") ?: "default"

    /** Runs [command] as the shell user and returns its output, trimmed. */
    fun shell(command: String): String {
        val output = instrumentation.uiAutomation.executeShellCommand(command)
        return ParcelFileDescriptor.AutoCloseInputStream(output).use { it.readBytes().decodeToString() }.trim()
    }

    fun dir(pass: String, sub: String? = null): File {
        val base = File(instrumentation.targetContext.filesDir, "measure/$pass/$variant")
        return (if (sub == null) base else File(base, sub)).also { it.mkdirs() }
    }

    /** The settings the shell reads back once per process: they do not change while one class runs. */
    private val settings: List<Pair<String, String>> by lazy {
        listOf(
            "wm_density" to shell("wm density"),
            "font_scale_setting" to shell("settings get system font_scale"),
            "font_weight_adjustment_setting" to shell("settings get secure font_weight_adjustment"),
            "contrast_setting" to shell("settings get secure contrast_level"),
            "theme_customization_setting" to shell("settings get secure theme_customization_overlay_packages"),
            "night_setting" to shell("cmd uimode night"),
            "force_rtl_setting" to shell("settings get global debug.force_rtl"),
            "app_locales_setting" to shell("cmd locale get-app-locales ${instrumentation.targetContext.packageName} --user 0"),
            "animator_duration_scale_setting" to shell("settings get global animator_duration_scale"),
            "transition_animation_scale_setting" to shell("settings get global transition_animation_scale"),
            "window_animation_scale_setting" to shell("settings get global window_animation_scale"),
        )
    }

    /**
     * Compose Material 3's version: its META-INF version file in the APK when
     * the build packed it, otherwise the version the build declared (the
     * dependency tree in run.sh's index.toml has the one resolved).
     */
    private val material3: Pair<String, String> by lazy {
        val stream = instrumentation.targetContext.classLoader
            .getResourceAsStream("META-INF/androidx.compose.material3_material3.version")
        if (stream != null) {
            stream.use { it.readBytes().decodeToString().trim() } to "META-INF/androidx.compose.material3_material3.version"
        } else {
            BuildConfig.COMPOSE_MATERIAL3 to "declared (BuildConfig.COMPOSE_MATERIAL3)"
        }
    }

    /** The `[context]` table of a fragment of [pass], read in [context] (the activity the controls ran in). */
    fun contextTable(pass: String, context: Context, clock: String, extra: List<Pair<String, Any?>> = emptyList()): String {
        val configuration = context.resources.configuration
        val night = configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
        val uiModeManager = context.getSystemService(UiModeManager::class.java)
        val entries = mutableListOf<Pair<String, Any?>>(
            "pass" to pass,
            "variant" to variant,
            "image" to (argument("image") ?: "not passed"),
            "density_dpi" to configuration.densityDpi,
            "density" to context.resources.displayMetrics.density,
            "font_scale" to configuration.fontScale,
            "night" to night,
            "contrast" to uiModeManager?.contrast,
            "locale" to configuration.locales.get(0)?.toLanguageTag(),
            "layout_direction" to if (configuration.layoutDirection == LayoutDirection.RTL) "rtl" else "ltr",
            "font_weight_adjustment" to configuration.fontWeightAdjustment,
            "animator_duration_scale" to ValueAnimator.getDurationScale(),
            "compose_material3" to material3.first,
            "compose_material3_source" to material3.second,
            "clock" to clock,
        )
        entries.addAll(settings)
        entries.addAll(extra)
        return Toml.table("[context]", entries)
    }

    /** #rrggbbaa of an ARGB colour. */
    fun rgba(color: Int): String =
        String.format(Locale.ROOT, "#%02x%02x%02x%02x", (color shr 16) and 0xff, (color shr 8) and 0xff, color and 0xff, (color ushr 24) and 0xff)

    fun pixel(bitmap: Bitmap, x: Int, y: Int): String? =
        if (x in 0 until bitmap.width && y in 0 until bitmap.height) rgba(bitmap.getPixel(x, y)) else null

    /** The colours of column [x] from [top] to [bottom] (inclusive), the rows outside the bitmap left out. */
    fun column(bitmap: Bitmap, x: Int, top: Int, bottom: Int): List<String> =
        (top..bottom).mapNotNull { pixel(bitmap, x, it) }

    /** The colours of row [y] from [left] to [right] (inclusive), the columns outside the bitmap left out. */
    fun row(bitmap: Bitmap, y: Int, left: Int, right: Int): List<String> =
        (left..right).mapNotNull { pixel(bitmap, it, y) }

    /** The box [left, top, right, bottom) of the pixels in the box given that differ from its top-left pixel, or null. */
    fun ink(bitmap: Bitmap, left: Int, top: Int, right: Int, bottom: Int): IntArray? {
        val l = left.coerceIn(0, bitmap.width)
        val t = top.coerceIn(0, bitmap.height)
        val r = right.coerceIn(0, bitmap.width)
        val b = bottom.coerceIn(0, bitmap.height)
        if (l >= r || t >= b) return null
        val reference = bitmap.getPixel(l, t)
        var minX = Int.MAX_VALUE
        var minY = Int.MAX_VALUE
        var maxX = -1
        var maxY = -1
        for (y in t until b) {
            for (x in l until r) {
                if (bitmap.getPixel(x, y) != reference) {
                    if (x < minX) minX = x
                    if (y < minY) minY = y
                    if (x > maxX) maxX = x
                    if (y > maxY) maxY = y
                }
            }
        }
        return if (maxX < 0) null else intArrayOf(minX, minY, maxX + 1, maxY + 1)
    }

    /** [bitmap] in a form its pixels can be read from (UiAutomation's screenshots are hardware bitmaps). */
    fun software(bitmap: Bitmap): Bitmap =
        if (bitmap.config == Bitmap.Config.HARDWARE) bitmap.copy(Bitmap.Config.ARGB_8888, false) else bitmap

    /** The whole screen as UiAutomation composes it, every window included. */
    fun screenshot(): Bitmap? = instrumentation.uiAutomation.takeScreenshot()?.let { software(it) }

    /**
     * Box (left, top, right, bottom) of the screen once two screenshots
     * [STABLE_GAP_MS] apart show it the same, up to [STABLE_TRIES]
     * screenshots (the last one then), or null when no screenshot came: the
     * compositor shows a test-clock frame on its own clock, and a window's
     * enter animation runs on the system's.
     */
    fun stableCrop(left: Int, top: Int, right: Int, bottom: Int): Bitmap? {
        var previous: Bitmap? = null
        repeat(STABLE_TRIES) {
            val screen = screenshot() ?: return previous
            val box = crop(screen, left, top, right, bottom) ?: return null
            if (previous?.sameAs(box) == true) return box
            previous = box
            Thread.sleep(STABLE_GAP_MS)
        }
        return previous
    }

    const val STABLE_GAP_MS = 200L
    const val STABLE_TRIES = 25

    fun savePng(bitmap: Bitmap, file: File) {
        file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
    }

    /** A copy of [box] (left, top, right, bottom) of [bitmap], clipped to it, or null when nothing is left. */
    fun crop(bitmap: Bitmap, left: Int, top: Int, right: Int, bottom: Int): Bitmap? {
        val l = left.coerceIn(0, bitmap.width)
        val t = top.coerceIn(0, bitmap.height)
        val r = right.coerceIn(0, bitmap.width)
        val b = bottom.coerceIn(0, bitmap.height)
        if (l >= r || t >= b) return null
        return Bitmap.createBitmap(bitmap, l, t, r - l, b - t)
    }

    /** A mouse pointer moved to (x, y) on the screen, injected as the mouse would send it (no button down). */
    fun mouseMove(x: Float, y: Float, action: Int = MotionEvent.ACTION_HOVER_MOVE): Boolean {
        val now = SystemClock.uptimeMillis()
        val properties = MotionEvent.PointerProperties().apply {
            id = 0
            toolType = MotionEvent.TOOL_TYPE_MOUSE
        }
        val coordinates = MotionEvent.PointerCoords().apply {
            this.x = x
            this.y = y
            pressure = 0f
            size = 1f
        }
        val event = MotionEvent.obtain(
            now, now, action, 1, arrayOf(properties), arrayOf(coordinates),
            0, 0, 1f, 1f, 0, 0, InputDevice.SOURCE_MOUSE, 0,
        )
        val injected = instrumentation.uiAutomation.injectInputEvent(event, true)
        event.recycle()
        return injected
    }

    /** One touch event at (x, y) on the screen; [downTime] is the gesture's. */
    fun touch(action: Int, x: Float, y: Float, downTime: Long): Boolean {
        val event = MotionEvent.obtain(downTime, SystemClock.uptimeMillis(), action, x, y, 0)
        event.source = InputDevice.SOURCE_TOUCHSCREEN
        val injected = instrumentation.uiAutomation.injectInputEvent(event, true)
        event.recycle()
        return injected
    }
}

/** TOML text: tables of key = value lines, the values written as [value] writes them. */
object Toml {
    fun table(header: String, entries: List<Pair<String, Any?>>): String {
        val text = StringBuilder("\n").append(header).append('\n')
        for ((key, entry) in entries) {
            if (entry != null) text.append(key).append(" = ").append(value(entry)).append('\n')
        }
        return text.toString()
    }

    fun record(entries: List<Pair<String, Any?>>): String = table("[[value]]", entries)

    fun value(item: Any): String = when (item) {
        is String -> quote(item)
        is Boolean, is Int, is Long -> item.toString()
        is Float -> number(item.toDouble(), item.toString())
        is Double -> number(item, item.toString())
        is IntArray -> item.joinToString(", ", "[", "]")
        is FloatArray -> item.joinToString(", ", "[", "]") { value(it) }
        is List<*> -> item.joinToString(", ", "[", "]") { if (it == null) quote("null") else value(it) }
        else -> quote(item.toString())
    }

    private fun number(value: Double, text: String): String = when {
        value.isNaN() -> "nan"
        value == Double.POSITIVE_INFINITY -> "inf"
        value == Double.NEGATIVE_INFINITY -> "-inf"
        else -> text
    }

    fun quote(text: String): String {
        val out = StringBuilder("\"")
        for (c in text) {
            when {
                c == '\\' -> out.append("\\\\")
                c == '"' -> out.append("\\\"")
                c == '\n' -> out.append("\\n")
                c == '\r' -> out.append("\\r")
                c == '\t' -> out.append("\\t")
                c < ' ' || c == '\u007f' -> out.append(String.format(Locale.ROOT, "\\u%04x", c.code))
                else -> out.append(c)
            }
        }
        return out.append('"').toString()
    }
}
