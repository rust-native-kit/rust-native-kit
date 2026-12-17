package dev.rnkit

import android.os.SystemClock
import android.view.InputDevice
import android.view.MotionEvent
import android.widget.LinearLayout
import android.widget.TextView

/** Two actual pointers delivered to the host view, with pointer indices distinct from IDs. */
internal fun checkOrbit(column: LinearLayout) {
    val surface = column.getChildAt(1)
    val title = column.getChildAt(0) as TextView
    val readout = column.getChildAt(2) as TextView
    val down = SystemClock.uptimeMillis()
    val density = surface.resources.displayMetrics.density
    var frame = 0
    fun touch(action: Int, vararg points: Triple<Int,Float,Float>) {
        val ids = Array(points.size) { i ->
            MotionEvent.PointerProperties().apply {
                id = points[i].first
                toolType = MotionEvent.TOOL_TYPE_FINGER
            }
        }
        val coordinates = Array(points.size) { i ->
            MotionEvent.PointerCoords().apply {
                x = points[i].second * density
                y = points[i].third * density
                pressure = 0.5f
                size = 0.08f
            }
        }
        val event = MotionEvent.obtain(down,down + 8L * frame++,action,points.size,ids,
            coordinates,0,0,1f,1f,0,0,InputDevice.SOURCE_TOUCHSCREEN,0)
        try {
            check(surface.dispatchTouchEvent(event)) { "Motion event $action was rejected" }
        } finally { event.recycle() }
    }
    val left = Triple(3,102f,55f)
    val right = Triple(7,162f,55f)
    val top = Triple(3,102f,65f)
    val bottom = Triple(7,102f,155f)
    val second = 1 shl MotionEvent.ACTION_POINTER_INDEX_SHIFT
    touch(MotionEvent.ACTION_DOWN, left)
    touch(MotionEvent.ACTION_POINTER_DOWN or second, left, right)
    touch(MotionEvent.ACTION_MOVE, top, Triple(7,162f,65f))
    check(readout.text == "100%  ·  0°") { "Pan triggered a pinch or rotation: ${readout.text}" }
    touch(MotionEvent.ACTION_MOVE, top, bottom)
    check(title.text == "두 손가락" && readout.text == "150%  ·  90°") { "Transform: ${readout.text}" }
    touch(MotionEvent.ACTION_POINTER_UP, top, bottom)
    touch(MotionEvent.ACTION_UP, bottom)
    check(title.text == "두 손가락" && readout.text == "150%  ·  90°") { "Lift reset the transform" }
    touch(MotionEvent.ACTION_DOWN, left)
    touch(MotionEvent.ACTION_MOVE, top)
    touch(MotionEvent.ACTION_CANCEL, top)
    check(title.text == "이동 취소")
}
