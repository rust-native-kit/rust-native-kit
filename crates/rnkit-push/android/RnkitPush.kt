package dev.rnkit.push

import android.app.Activity
import android.app.Application
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Bundle
import com.google.firebase.FirebaseApp
import com.google.firebase.messaging.FirebaseMessaging
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import java.util.function.Consumer
import org.json.JSONObject

private const val CHANNEL = "rnkit"

/** Rust calls the functions below by name. Every event goes back as JSON. */
object RnkitPush : Application.ActivityLifecycleCallbacks {
    private var context: Context? = null
    private var launcher: ComponentName? = null
    private var shown = 0
    @Volatile private var quiet = false
    @Volatile private var sink: Consumer<String>? = null

    fun install(activity: Activity): AutoCloseable {
        if (context == null) {
            context = activity.applicationContext
            activity.application.registerActivityLifecycleCallbacks(this)
            channel(activity)
        }
        launcher = activity.componentName
        // The kit reads this Intent next, so the tap that started the app is a link by then.
        link(activity.intent)?.let {
            activity.intent = Intent(activity.intent).setAction(Intent.ACTION_VIEW).setData(it)
        }
        return AutoCloseable { }
    }

    @JvmStatic fun start(events: Consumer<String>) { sink = events }
    @JvmStatic fun quiet(on: Boolean) { quiet = on }

    @JvmStatic fun register() {
        val app = context ?: return tell("unsupported")
        if (FirebaseApp.getApps(app).isEmpty()) {
            return tell("failed", "set google_services under [package.metadata.rnkit.android] in Cargo.toml")
        }
        val messaging = FirebaseMessaging.getInstance()
        // From now on Firebase reports a new identifier by itself.
        messaging.isAutoInitEnabled = true
        messaging.register().addOnFailureListener { tell("failed", it.message ?: it.toString()) }
    }

    @JvmStatic fun unregister() {
        val app = context ?: return
        if (FirebaseApp.getApps(app).isEmpty()) return
        val messaging = FirebaseMessaging.getInstance()
        messaging.isAutoInitEnabled = false
        messaging.unregister()
    }

    internal fun tell(kind: String, value: Any? = null) {
        val text = if (value == null) JSONObject.quote(kind) else JSONObject().put(kind, value).toString()
        sink?.accept(text)
    }

    internal fun received(service: Context, message: RemoteMessage) {
        val data = message.data.toMutableMap()
        val title = message.notification?.title ?: data.remove("title").orEmpty()
        val body = message.notification?.body ?: data.remove("body").orEmpty()
        val link = data.remove("link")
        tell(
            "message",
            JSONObject().put("title", title).put("body", body).put("link", link ?: JSONObject.NULL)
                .put("data", JSONObject(data as Map<*, *>))
        )
        // Without a text the message is only for the app.
        if (title.isEmpty() && body.isEmpty() || quiet && shown > 0) return
        show(service, message.notification?.tag ?: message.messageId.orEmpty(), title, body, link)
    }

    private fun channel(context: Context): NotificationManager {
        val manager = context.getSystemService(NotificationManager::class.java)
        val label = context.packageManager.getApplicationLabel(context.applicationInfo)
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL, label, NotificationManager.IMPORTANCE_DEFAULT)
        )
        return manager
    }

    private fun show(context: Context, id: String, title: String, body: String, link: String?) {
        val manager = channel(context)
        val app = context.packageManager.getApplicationInfo(context.packageName, PackageManager.GET_META_DATA)
        val icon = app.metaData?.getInt("dev.rnkit.notification_icon", 0) ?: 0
        val open = context.packageManager.getLaunchIntentForPackage(context.packageName)
        if (open != null && link != null) open.setAction(Intent.ACTION_VIEW).setData(Uri.parse(link))
        val notice = Notification.Builder(context, CHANNEL)
            .setSmallIcon(if (icon != 0) icon else if (app.icon != 0) app.icon else android.R.drawable.sym_def_app_icon)
            .setContentTitle(title)
            .setContentText(body)
            .setStyle(Notification.BigTextStyle().bigText(body))
            .setAutoCancel(true)
        if (open != null) notice.setContentIntent(
            PendingIntent.getActivity(
                context, id.hashCode(), open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )
        )
        manager.notify(id, 0, notice.build())
    }

    /** Firebase shows a `notification` message of a closed app itself. A tap then has the link in the extras. */
    private fun link(intent: Intent?): Uri? {
        if (intent == null || intent.data != null || !intent.hasExtra("google.message_id")) return null
        return intent.getStringExtra("link")?.let(Uri::parse)
    }

    override fun onActivityResumed(activity: Activity) {
        if (activity.componentName != launcher) return
        val link = link(activity.intent) ?: return
        // The app was already open. Hand it the link as another app would.
        activity.intent = Intent(activity.intent).apply { removeExtra("link") }
        activity.startActivity(
            Intent(Intent.ACTION_VIEW, link).setComponent(activity.componentName)
                .addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP)
        )
    }
    override fun onActivityStarted(activity: Activity) { shown++ }
    override fun onActivityStopped(activity: Activity) { shown-- }
    override fun onActivityCreated(activity: Activity, state: Bundle?) = Unit
    override fun onActivityPaused(activity: Activity) = Unit
    override fun onActivityDestroyed(activity: Activity) = Unit
    override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
}

/** The build names this service in the manifest. */
class RnkitMessages : FirebaseMessagingService() {
    override fun onRegistered(installationId: String) =
        RnkitPush.tell("token", JSONObject().put("service", "fcm").put("fid", installationId))
    override fun onMessageReceived(message: RemoteMessage) = RnkitPush.received(this, message)
}
