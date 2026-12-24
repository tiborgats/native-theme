package dev.nativetheme.androidhost

import android.app.Activity
import android.graphics.Bitmap
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.view.Choreographer
import android.view.PixelCopy
import java.io.File
import java.util.Collections
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

/** A line of pixels a sample keeps: column [at] (x) or row [at] (y), in the sampled image's coordinates. */
data class Line(val name: String, val vertical: Boolean, val at: Int)

/** One sample on the device's clock: uptime ms when it was asked and when its pixels were there, and its lines. */
class Sample(val askedMs: Long, val doneMs: Long, val result: Int, val lines: List<IntArray>, val readout: List<Pair<String, Any?>>)

/**
 * Samples pixels on the device's real clock for [durationMs]: from the
 * activity's window by PixelCopy once per Choreographer frame (one copy in
 * flight at a time, so a slow copy skips frames, and the sample says when
 * it was asked and done), or from the screen by UiAutomation screenshots in
 * a loop ([screen]: every window and the dim layer). [readout] runs on the
 * main thread at each window sample (a list's offsets).
 */
class FrameSampler(
    private val activity: Activity?,
    private val lines: List<Line>,
    private val durationMs: Long,
    private val screen: Boolean = false,
    private val readout: () -> List<Pair<String, Any?>> = { emptyList() },
) {
    val samples: MutableList<Sample> = Collections.synchronizedList(mutableListOf())
    private val done = CountDownLatch(1)
    var startMs = 0L
        private set

    /** Starts sampling; call [await] for the end. A window sampler must be started on the main thread. */
    fun start() {
        startMs = SystemClock.uptimeMillis()
        if (screen) {
            Thread {
                while (SystemClock.uptimeMillis() - startMs < durationMs) {
                    val asked = SystemClock.uptimeMillis()
                    val bitmap = Probe.screenshot()
                    val doneAt = SystemClock.uptimeMillis()
                    if (bitmap != null) {
                        samples.add(Sample(asked, doneAt, PixelCopy.SUCCESS, extract(bitmap), emptyList()))
                    } else {
                        samples.add(Sample(asked, doneAt, -1, emptyList(), emptyList()))
                    }
                }
                done.countDown()
            }.start()
            return
        }
        val window = activity?.window
        val view = window?.decorView
        if (window == null || view == null || view.width <= 0 || view.height <= 0) {
            done.countDown()
            return
        }
        val bitmap = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
        val thread = HandlerThread("frame-sampler").also { it.start() }
        val handler = Handler(thread.looper)
        val busy = AtomicBoolean(false)
        val choreographer = Choreographer.getInstance()
        val callback = object : Choreographer.FrameCallback {
            override fun doFrame(frameTimeNanos: Long) {
                val now = SystemClock.uptimeMillis()
                if (now - startMs >= durationMs) {
                    handler.post {
                        thread.quitSafely()
                        done.countDown()
                    }
                    return
                }
                if (busy.compareAndSet(false, true)) {
                    val asked = frameTimeNanos / 1_000_000
                    val values = readout()
                    PixelCopy.request(window, bitmap, { result ->
                        val doneAt = SystemClock.uptimeMillis()
                        samples.add(Sample(asked, doneAt, result, if (result == PixelCopy.SUCCESS) extract(bitmap) else emptyList(), values))
                        busy.set(false)
                    }, handler)
                }
                choreographer.postFrameCallback(this)
            }
        }
        choreographer.postFrameCallback(callback)
    }

    fun await(): Boolean = done.await(durationMs + 10_000, TimeUnit.MILLISECONDS)

    private fun extract(bitmap: Bitmap): List<IntArray> = lines.map { line ->
        if (line.vertical) {
            val x = line.at.coerceIn(0, bitmap.width - 1)
            IntArray(bitmap.height).also { bitmap.getPixels(it, 0, 1, x, 0, 1, bitmap.height) }
        } else {
            val y = line.at.coerceIn(0, bitmap.height - 1)
            IntArray(bitmap.width).also { bitmap.getPixels(it, 0, bitmap.width, 0, y, bitmap.width, 1) }
        }
    }

    /**
     * Writes one strip PNG per line, <prefix>-<line>.png: a column line's
     * samples side by side (x = sample), a row line's one under the other
     * (y = sample); and returns the samples as TOML, times relative to [startMs].
     */
    fun write(dir: File, prefix: String, case: String, rows: List<String>): String {
        val list = synchronized(samples) { samples.toList() }.filter { it.lines.size == lines.size }
        val text = StringBuilder()
        for ((index, line) in lines.withIndex()) {
            val length = list.maxOfOrNull { it.lines[index].size } ?: 0
            if (list.isEmpty() || length == 0) continue
            val strip = if (line.vertical) {
                Bitmap.createBitmap(list.size, length, Bitmap.Config.ARGB_8888)
            } else {
                Bitmap.createBitmap(length, list.size, Bitmap.Config.ARGB_8888)
            }
            for ((i, sample) in list.withIndex()) {
                val pixels = sample.lines[index]
                if (line.vertical) {
                    strip.setPixels(pixels, 0, 1, i, 0, 1, pixels.size)
                } else {
                    strip.setPixels(pixels, 0, pixels.size, 0, i, pixels.size, 1)
                }
            }
            val png = "$prefix-${line.name}.png"
            Probe.savePng(strip, File(dir, png))
            text.append(
                Toml.record(
                    listOf(
                        "specimen" to case,
                        "part" to line.name,
                        "property" to "strip",
                        "png" to png,
                        "line" to if (line.vertical) "column" else "row",
                        "at_px" to line.at,
                        "samples" to list.size,
                        "layout" to if (line.vertical) "x = sample, y = row of the line" else "y = sample, x = column of the line",
                        "source" to if (screen) "UiAutomation.takeScreenshot" else "PixelCopy of the window per Choreographer frame",
                        "clock" to "device",
                        "rows" to rows,
                    )
                )
            )
        }
        var stripIndex = 0
        for ((i, sample) in synchronized(samples) { samples.toList() }.withIndex()) {
            val inStrip = sample.lines.size == lines.size
            text.append(
                Toml.record(
                    listOf(
                        "specimen" to case,
                        "property" to "sample",
                        "index" to i,
                        "strip_index" to if (inStrip) stripIndex else null,
                        "asked_ms" to sample.askedMs - startMs,
                        "done_ms" to sample.doneMs - startMs,
                        "result" to sample.result,
                        "clock" to "device",
                    ) + sample.readout
                )
            )
            if (inStrip) stripIndex++
        }
        return text.toString()
    }
}
