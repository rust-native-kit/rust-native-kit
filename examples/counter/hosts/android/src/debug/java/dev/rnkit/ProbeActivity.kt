package dev.rnkit

import android.app.Activity
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.drawable.RippleDrawable
import android.os.Bundle
import android.util.Log
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView

/** UI-thread transfer cost. No drawing or presentation is timed here. */
class ProbeActivity : Activity() {
    private external fun measure(target: AndroidViews, count: Int, multiple: Boolean,
        korean: Boolean, packed: Boolean, rounds: Int): Long
    private external fun measureNative(root: FrameLayout, count: Int, multiple: Boolean,
        korean: Boolean, rounds: Int): Long

    // Read the installed drawable. Android may detach or copy the shape
    // passed to a RippleDrawable, so checking constructor arguments misses bugs.
    private fun checkAccent(column: LinearLayout) {
        val row = column.getChildAt(2) as LinearLayout
        val button = row.getChildAt(2) as Button
        check(button.currentTextColor == 0xffffffff.toInt())
        val background = button.background as RippleDrawable
        val pixels = Bitmap.createBitmap(128, 128, Bitmap.Config.ARGB_8888)
        background.setBounds(0, 0, 128, 128)
        background.draw(Canvas(pixels))
        check(pixels.getPixel(64, 64) == 0xff2f55e6.toInt())
        check(pixels.getPixel(0, 0) == 0)
        pixels.recycle()
        check(button.performClick())
        check((row.getChildAt(1) as TextView).text == "1")
    }

    // A previously queued callback must not write the replacement Activity.
    private fun checkPreviousSwitch(root: FrameLayout) {
        fun row() = (root.getChildAt(0) as LinearLayout).getChildAt(0) as LinearLayout
        fun toggle() = row().getChildAt(1) as android.widget.Switch
        val first = NativeCounterHost(root, 0L, 1)
        val old = toggle()
        val next = NativeCounterHost(root, first.detach(), 1)
        val current = toggle()
        val label = row().getChildAt(0) as TextView
        check(old !== current && !old.isAttachedToWindow)
        old.toggle()
        check(!current.isChecked && label.text == "Off")
        current.toggle()
        check(current.isChecked && label.text == "On")
        old.toggle()
        check(current.isChecked && label.text == "On")
        next.dispose()
        current.toggle()
        Log.i("RnkitProbe", "detached switch ignored, live switch OK")
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        System.loadLibrary("counter_native")
        val root = FrameLayout(this)
        setContentView(root)
        // Exercise the actual listener and native callback without relying on
        // the emulator's delivery rate for externally injected touch events.
        // The same checks for views made by Kotlin (direct, packed) and by Rust.
        for (mode in listOf("direct", "packed", "rust")) {
            val packed = mode == "packed"
            fun connect(previous: Long): Host =
                if (mode == "rust") NativeCounterHost(root, previous) else CounterHost(root, packed, previous)
            val host = connect(0)
            val column = root.getChildAt(0) as LinearLayout
            val row = column.getChildAt(1) as LinearLayout
            val button = row.getChildAt(2) as Button
            val label = row.getChildAt(1) as TextView
            repeat(64) { index ->
                check(button.performClick())
                check(label.text.toString() == (index + 1).toString())
            }
            val next = connect(host.detach())
            check(!button.performClick())
            val restored = (root.getChildAt(0) as LinearLayout).getChildAt(1) as LinearLayout
            check((restored.getChildAt(1) as TextView).text == "64")
            checkAccent(root.getChildAt(0) as LinearLayout)
            next.dispose()
            Log.i("RnkitProbe", "$mode 64 activations, reconnect and stale button OK")
        }
        checkPreviousSwitch(root)
        val views = object : AndroidViews(root) {
            override fun clicked(id: Long) = Unit
        }
        views.create(1, 1, 0)
        for (id in 2L..65L) views.create(3, id, 1)
        val stack = root.getChildAt(0) as LinearLayout
        // Rust builds the same 64 labels below a root of its own, in the same window.
        val nativeRoot = FrameLayout(this)
        root.addView(nativeRoot)
        val cases = ArrayDeque<Triple<Int, Boolean, Boolean>>()
        for (count in listOf(1,4,16,64)) for (many in listOf(false,true))
            for (korean in listOf(false,true)) cases.add(Triple(count, many, korean))

        fun runNext() {
            if (isFinishing || isDestroyed) return
            if (cases.isEmpty()) {
                Log.i("RnkitProbe", "PASS")
                finish()
                return
            }
            val (count, many, korean) = cases.removeFirst()
            val times = mapOf("direct" to mutableListOf<Long>(), "packed" to mutableListOf(), "rust" to mutableListOf())
            val order = listOf("direct", "packed", "rust")
            for (n in 0..5) {
                // Rotate the order, so that no path always runs first.
                for (step in 0..2) {
                    val mode = order[(n + step) % 3]
                    val rounds = if (n == 0) 10 else 40
                    val duration = if (mode == "rust") measureNative(nativeRoot, count, many, korean, rounds)
                        else measure(views, count, many, korean, mode == "packed", rounds)
                    check(duration > 0)
                    if (n > 0) times.getValue(mode).add(duration)
                    val labels = if (mode == "rust") nativeRoot.getChildAt(0) as LinearLayout else stack
                    for (index in 0 until if (many) count else 1) {
                        val value = if (many) index else count - 1
                        val expected = (if (korean) "애랑 " else "") + "1-$value"
                        check((labels.getChildAt(index) as TextView).text.toString() == expected)
                    }
                }
            }
            fun median(mode: String) = times.getValue(mode).sorted()[2]
            Log.i("RnkitProbe", "count=$count many=$many korean=$korean directNs=${median("direct")} packedNs=${median("packed")} rustNs=${median("rust")}")
            root.postOnAnimation { runNext() }
        }
        root.post { runNext() }
    }
}
