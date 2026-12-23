package dev.rnkit

import android.app.Fragment
import android.content.Intent
import android.content.pm.PackageManager
import java.util.function.BiFunction
import java.util.function.Consumer

/**
 * Hears what the system answers in an Activity that the kit did not write. It
 * shows nothing. Android can make it anew from its name after the app was
 * gone, and then nobody waits for an answer any more.
 */
@Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
class RnkitResults : Fragment(), Consumer<BiFunction<Any, Any?, Any?>> {
    private var report: BiFunction<Any, Any?, Any?>? = null

    override fun accept(report: BiFunction<Any, Any?, Any?>) {
        this.report = report
    }

    private fun tell(code: Int, result: Int, data: Intent?) {
        report?.apply((code.toLong() shl 32) or (result.toLong() and 0xffffffffL), data)
    }

    override fun onActivityResult(code: Int, result: Int, data: Intent?) = tell(code, result, data)

    override fun onRequestPermissionsResult(
        code: Int,
        names: Array<String>,
        results: IntArray,
    ) = tell(code, if (results.contains(PackageManager.PERMISSION_GRANTED)) 1 else 0, null)
}
