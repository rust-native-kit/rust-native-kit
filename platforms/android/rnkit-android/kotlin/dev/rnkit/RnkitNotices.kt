package dev.rnkit

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.Uri
import org.json.JSONObject

/**
 * Shows a notification at a later time. The app can be closed by then, so
 * this runs without the Rust library. A restart of the phone drops every
 * alarm, and the list in the preferences brings them back.
 */
class RnkitNotices : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val waiting = context.getSharedPreferences("rnkit-notices", Context.MODE_PRIVATE)
        val id = intent.data?.schemeSpecificPart
        when (intent.action) {
            "dev.rnkit.notice.PLAN" -> {
                if (id == null) return
                val entry = JSONObject()
                    .put("title", intent.getStringExtra("title"))
                    .put("body", intent.getStringExtra("body"))
                    .put("link", intent.getStringExtra("link"))
                    .put("at", intent.getLongExtra("at", 0))
                waiting.edit().putString(id, entry.toString()).apply()
                plan(context, id, entry.getLong("at"))
            }
            "dev.rnkit.notice.CANCEL" -> {
                if (id == null) return
                waiting.edit().remove(id).apply()
                context.getSystemService(AlarmManager::class.java).cancel(alarm(context, id))
                context.getSystemService(NotificationManager::class.java).cancel(id, 0)
            }
            "dev.rnkit.notice.SHOW" -> {
                val text = id?.let { waiting.getString(it, null) } ?: return
                waiting.edit().remove(id).apply()
                show(context, id, JSONObject(text))
            }
            // An update of the app drops its alarms as well.
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED ->
                for ((key, text) in waiting.all) {
                    if (text is String) plan(context, key, JSONObject(text).getLong("at"))
                }
        }
    }

    private fun alarm(context: Context, id: String): PendingIntent {
        val intent = Intent("dev.rnkit.notice.SHOW", Uri.fromParts("rnkit-notice", id, null))
            .setClass(context, RnkitNotices::class.java)
        return PendingIntent.getBroadcast(
            context, 0, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun plan(context: Context, id: String, at: Long) {
        // Exact alarms need a permission that Google Play gives to few apps.
        context.getSystemService(AlarmManager::class.java)
            .setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, alarm(context, id))
    }

    private fun show(context: Context, id: String, entry: JSONObject) {
        val manager = context.getSystemService(NotificationManager::class.java)
        val app = context.applicationInfo
        val label = context.packageManager.getApplicationLabel(app)
        manager.createNotificationChannel(
            NotificationChannel("rnkit", label, NotificationManager.IMPORTANCE_DEFAULT)
        )
        val open = context.packageManager.getLaunchIntentForPackage(context.packageName)
        val link = entry.optString("link")
        if (open != null && link.isNotEmpty()) open.setAction(Intent.ACTION_VIEW).setData(Uri.parse(link))
        val data = context.packageManager
            .getApplicationInfo(context.packageName, android.content.pm.PackageManager.GET_META_DATA).metaData
        val icon = data?.getInt("dev.rnkit.notification_icon", 0) ?: 0
        val notice = Notification.Builder(context, "rnkit")
            .setSmallIcon(if (icon != 0) icon else if (app.icon != 0) app.icon else android.R.drawable.sym_def_app_icon)
            .setContentTitle(entry.optString("title"))
            .setContentText(entry.optString("body"))
            .setAutoCancel(true)
        if (open != null) notice.setContentIntent(
            PendingIntent.getActivity(context, id.hashCode(), open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        )
        manager.notify(id, 0, notice.build())
    }
}
