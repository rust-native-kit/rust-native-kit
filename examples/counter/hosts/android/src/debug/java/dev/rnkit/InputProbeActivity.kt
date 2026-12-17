package dev.rnkit

import android.app.Activity
import android.os.Bundle
import android.util.Log
import android.view.MotionEvent
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView

/** Compare the same Android button with Kotlin-only and Rust listeners. */
class InputProbeActivity : Activity() {
    private lateinit var host: CounterHost
    private var down = 0
    private var up = 0
    private var cancelled = 0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = FrameLayout(this)
        setContentView(root)
        val mode = intent.getStringExtra("mode")
        host = CounterHost(root, mode == "packed", 0)
        val column = root.getChildAt(0) as LinearLayout
        val row = column.getChildAt(1) as LinearLayout
        val button = row.getChildAt(2) as Button
        val label = row.getChildAt(1) as TextView
        if (mode == "kotlin") {
            var count = 0
            button.setOnClickListener { label.text = (++count).toString() }
        }
        button.setOnTouchListener { _, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> down++
                MotionEvent.ACTION_UP -> up++
                MotionEvent.ACTION_CANCEL -> cancelled++
            }
            Log.i("RnkitTouch", "$mode down=$down up=$up cancel=$cancelled")
            false
        }
    }

    override fun onDestroy() {
        host.dispose()
        super.onDestroy()
    }
}
