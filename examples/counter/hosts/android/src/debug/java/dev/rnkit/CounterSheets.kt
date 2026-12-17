package dev.rnkit

import android.content.Context
import com.google.android.material.bottomsheet.BottomSheetBehavior
import com.google.android.material.bottomsheet.BottomSheetDialog
import com.google.android.material.bottomsheet.BottomSheetDragHandleView

internal object CounterSheets {
    fun sheet(context: Context, canClose: Boolean, width: Int) =
        BottomSheetDialog(context, com.google.android.material.R.style.Theme_Material3_DayNight_BottomSheetDialog).apply {
            behavior.maxWidth = width
            behavior.isDraggable = canClose
            behavior.skipCollapsed = true
            behavior.state = BottomSheetBehavior.STATE_EXPANDED
        }
    fun handle(context: Context) = BottomSheetDragHandleView(context)
}
