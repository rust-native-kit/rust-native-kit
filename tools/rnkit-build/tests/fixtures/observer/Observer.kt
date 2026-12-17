package dev.rnkit.example

import android.app.Activity
import android.util.Log

object Observer {
    fun install(activity: Activity): AutoCloseable {
        check(activity.window.decorView.tag == null)
        activity.window.decorView.tag = this
        Log.i("RnkitObserver", "attached")
        return AutoCloseable {
            check(activity.window.decorView.tag === this)
            activity.window.decorView.tag = null
            Log.i("RnkitObserver", "detached")
        }
    }
}
