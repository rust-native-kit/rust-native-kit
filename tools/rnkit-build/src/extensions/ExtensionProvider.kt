package dev.rnkit.generated

import android.app.Activity
import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.net.Uri
import android.os.Bundle
import java.util.IdentityHashMap

/** Install directly on each launcher Activity. No reflection or per-event lookup. */
class ExtensionProvider : ContentProvider(), Application.ActivityLifecycleCallbacks {
    private val instances = IdentityHashMap<Activity, ArrayDeque<AutoCloseable>>()
    private var launcher: String? = null

    override fun onCreate(): Boolean {
        val app = requireNotNull(context).applicationContext as Application
        launcher = app.packageManager.getLaunchIntentForPackage(app.packageName)?.component?.className
        app.registerActivityLifecycleCallbacks(this)
        return true
    }

    override fun onActivityCreated(activity: Activity, state: Bundle?) {
        if (launcher == null || activity.componentName.className != launcher || instances.containsKey(activity)) return
        val active = ArrayDeque<AutoCloseable>()
        instances[activity] = active
        try {
__INSTALL__
        } catch (cause: Throwable) {
            runCatching { onActivityDestroyed(activity) }.exceptionOrNull()?.let(cause::addSuppressed)
            throw cause
        }
    }

    override fun onActivityDestroyed(activity: Activity) {
        val active = instances.remove(activity) ?: return
        var failure: Throwable? = null
        while (active.isNotEmpty()) {
            try { active.removeLast().close() } catch (cause: Throwable) {
                if (failure == null) failure = cause else failure.addSuppressed(cause)
            }
        }
        failure?.let { throw it }
    }
    override fun onActivityPaused(activity: Activity) = Unit
    override fun onActivityResumed(activity: Activity) = Unit
    override fun onActivityStopped(activity: Activity) = Unit
    override fun onActivityStarted(activity: Activity) = Unit
    override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
    override fun query(uri: Uri, projection: Array<out String>?, selection: String?,
                       args: Array<out String>?, sort: String?): Cursor? = null
    override fun getType(uri: Uri): String? = null
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<out String>?): Int = 0
    override fun delete(uri: Uri, selection: String?, args: Array<out String>?): Int = 0
}
