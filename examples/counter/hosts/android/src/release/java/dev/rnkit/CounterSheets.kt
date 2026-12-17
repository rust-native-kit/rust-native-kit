package dev.rnkit

import android.content.Context

/** The release sample exercises the platform fallback without the Material dependency. */
@Suppress("UNUSED_PARAMETER")
internal object CounterSheets {
    fun sheet(context: Context, canClose: Boolean, width: Int): android.app.Dialog? = null
    fun handle(context: Context): android.view.View? = null
}
