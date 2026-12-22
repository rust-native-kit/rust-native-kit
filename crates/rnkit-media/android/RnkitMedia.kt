package dev.rnkit.media

import android.app.Activity
import android.content.ComponentCallbacks2
import android.content.Context
import android.content.res.Configuration
import android.media.MediaRecorder
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import androidx.annotation.OptIn
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.ui.AspectRatioFrameLayout
import androidx.media3.ui.PlayerView
import java.io.File
import java.util.function.BiFunction
import java.util.function.Consumer

/** A player outlives the Activity after a rotation, so it lives in the app. */
object RnkitMediaApp {
    internal var context: Context? = null

    @JvmStatic
    fun install(activity: Activity): AutoCloseable {
        context = activity.applicationContext
        return AutoCloseable {}
    }
}

private const val SPLIT = "\u001f"

/** Rust asks for a player or a recorder and then speaks to it in words. */
class RnkitMedia : BiFunction<String, Consumer<String>, BiFunction<String, Any?, Any?>> {
    override fun apply(kind: String, report: Consumer<String>): BiFunction<String, Any?, Any?> {
        val context = checkNotNull(RnkitMediaApp.context) { "package the RNKit media extension" }
        return if (kind == "player") Playing(context, report) else Recording(context, report)
    }
}

private class Playing(private val context: Context, private val report: Consumer<String>) :
    BiFunction<String, Any?, Any?>, Player.Listener, ComponentCallbacks2 {
    private val clock = Handler(Looper.getMainLooper())
    private val player = ExoPlayer.Builder(context).build().also {
        val sound = AudioAttributes.Builder()
            .setUsage(C.USAGE_MEDIA)
            .setContentType(C.AUDIO_CONTENT_TYPE_MOVIE)
            .build()
        it.setAudioAttributes(sound, true)
        it.setHandleAudioBecomingNoisy(true)
        it.addListener(this)
    }
    private val tick = object : Runnable {
        override fun run() {
            tell()
            if (player.isPlaying) clock.postDelayed(this, 250)
        }
    }

    init {
        context.registerComponentCallbacks(this)
    }

    override fun apply(command: String, value: Any?): Any? {
        when (command) {
            "load" -> {
                player.setMediaItem(MediaItem.fromUri(value as String))
                player.playWhenReady = false
                player.prepare()
            }
            "file" -> {
                player.setMediaItem(MediaItem.fromUri(Uri.fromFile(File(value as String))))
                player.playWhenReady = false
                player.prepare()
            }
            "play" -> {
                if (player.playbackState == Player.STATE_ENDED) player.seekTo(0)
                if (player.playerError != null) player.prepare()
                player.play()
            }
            "pause" -> player.pause()
            "seek" -> player.seekTo((value as String).toLong())
            "volume" -> player.volume = (value as String).toFloat()
            "rate" -> player.setPlaybackSpeed((value as String).toFloat())
            "repeat" -> player.repeatMode = if (value == "true") Player.REPEAT_MODE_ONE else Player.REPEAT_MODE_OFF
            "view" -> return Screen(value as Context).also { it.player = player }
            "release" -> {
                clock.removeCallbacks(tick)
                context.unregisterComponentCallbacks(this)
                player.release()
                return null
            }
        }
        tell()
        return null
    }

    private fun tell() {
        val state = when {
            player.playerError != null -> "failed"
            player.playbackState == Player.STATE_IDLE -> "idle"
            player.playbackState == Player.STATE_BUFFERING -> "loading"
            player.playbackState == Player.STATE_ENDED -> "ended"
            player.isPlaying -> "playing"
            else -> "paused"
        }
        val length = player.duration.takeIf { it != C.TIME_UNSET } ?: -1
        val error = player.playerError?.let { it.errorCodeName + ": " + it.message }.orEmpty()
        report.accept(listOf(state, player.currentPosition, length, player.bufferedPosition, error).joinToString(SPLIT))
    }

    override fun onEvents(player: Player, events: Player.Events) {
        clock.removeCallbacks(tick)
        tick.run()
    }

    override fun onPlayerError(error: PlaybackException) = tell()

    // Behind other apps only a media service may go on playing.
    override fun onTrimMemory(level: Int) {
        if (level == ComponentCallbacks2.TRIM_MEMORY_UI_HIDDEN) player.pause()
    }

    override fun onConfigurationChanged(next: Configuration) = Unit

    @Deprecated("Android calls it")
    override fun onLowMemory() = Unit
}

/** Rust sends how the picture looks, and nothing when the view goes away. */
@OptIn(UnstableApi::class)
private class Screen(context: Context) : PlayerView(context), Consumer<String> {
    override fun accept(look: String) {
        if (look.isEmpty()) {
            player = null
            return
        }
        val (controls, fit) = look.split(SPLIT)
        useController = controls == "true"
        resizeMode = when (fit) {
            "cover" -> AspectRatioFrameLayout.RESIZE_MODE_ZOOM
            "fill" -> AspectRatioFrameLayout.RESIZE_MODE_FILL
            else -> AspectRatioFrameLayout.RESIZE_MODE_FIT
        }
    }
}

private class Recording(private val context: Context, private val report: Consumer<String>) :
    BiFunction<String, Any?, Any?> {
    private val clock = Handler(Looper.getMainLooper())
    private var recorder: MediaRecorder? = null
    private var file: File? = null
    private var since = 0L
    private val tick = object : Runnable {
        override fun run() {
            val now = recorder ?: return
            report.accept(listOf(now.maxAmplitude / 32767f, SystemClock.elapsedRealtime() - since).joinToString(SPLIT))
            clock.postDelayed(this, 100)
        }
    }

    /** Null, or what went wrong after `!`. Stopping answers with the file and its length. */
    override fun apply(command: String, value: Any?): Any? = try {
        when (command) {
            "start" -> start()
            "stop" -> {
                val length = SystemClock.elapsedRealtime() - since
                val made = file
                finish()
                listOf(made?.path, length).joinToString(SPLIT)
            }
            else -> {
                val made = file
                runCatching { finish() }
                made?.delete()
                null
            }
        }
    } catch (cause: Exception) {
        close()
        "!" + (cause.message ?: cause.javaClass.simpleName)
    }

    private fun start(): Any? {
        val made = File(context.cacheDir, "recording-${System.currentTimeMillis()}.m4a")
        @Suppress("DEPRECATION")
        val next = if (Build.VERSION.SDK_INT >= 31) MediaRecorder(context) else MediaRecorder()
        recorder = next
        file = made
        next.setAudioSource(MediaRecorder.AudioSource.MIC)
        next.setOutputFormat(MediaRecorder.OutputFormat.MPEG_4)
        next.setAudioEncoder(MediaRecorder.AudioEncoder.AAC)
        next.setAudioSamplingRate(44_100)
        next.setAudioEncodingBitRate(128_000)
        next.setOutputFile(made)
        next.prepare()
        next.start()
        since = SystemClock.elapsedRealtime()
        clock.postDelayed(tick, 100)
        return null
    }

    private fun finish() {
        try {
            recorder?.stop()
        } finally {
            close()
        }
    }

    private fun close() {
        clock.removeCallbacks(tick)
        recorder?.release()
        recorder = null
        file = null
    }
}
