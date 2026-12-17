package dev.rnkit

import android.widget.FrameLayout

/** The counter with views that Rust creates itself. Kotlin only passes the root. */
class NativeCounterHost(root: FrameLayout, previous: Long, screen: Int = 0) : Host {
    companion object { init { System.loadLibrary("counter_native") } }

    private external fun open(root: FrameLayout, previous: Long, screen: Int): Long
    private external fun systemBack(key: Long): Boolean
    fun onBack(): Boolean = key != 0L && systemBack(key)
    private external fun disconnect(key: Long)
    private external fun close(key: Long)

    private var key = open(root, previous, screen).also { check(it != 0L) }

    override fun detach(): Long {
        val token = key
        key = 0L
        if (token != 0L) disconnect(token)
        return token
    }

    override fun dispose() {
        val token = detach()
        if (token != 0L) close(token)
    }
}
