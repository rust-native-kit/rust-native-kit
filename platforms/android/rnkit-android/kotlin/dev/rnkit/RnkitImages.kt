package dev.rnkit

import android.content.ComponentCallbacks2
import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.ImageDecoder
import android.graphics.Matrix
import android.media.ExifInterface
import android.os.Build
import android.os.Handler
import android.os.Looper
import okhttp3.Cache
import okhttp3.Call
import okhttp3.Callback
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import java.io.ByteArrayInputStream
import java.io.IOException
import java.nio.ByteBuffer
import java.util.concurrent.Future
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import kotlin.math.ceil

/** Only a completed, sampled Bitmap crosses to the Rust UI thread. */
@Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
object RnkitImages : ComponentCallbacks2 {
    private const val LIMIT = 16L * 1024 * 1024
    private val main = Handler(Looper.getMainLooper())
    private val calls = mutableMapOf<Long, Call>()
    private var client: OkHttpClient? = null
    private var registered = false
    private val resources = mutableMapOf<Long, Future<*>>()
    private val decodes by lazy {
        ThreadPoolExecutor(2, 2, 30, TimeUnit.SECONDS, LinkedBlockingQueue()).apply {
            allowCoreThreadTimeOut(true)
        }
    }
    private external fun finish(job: Long, image: Bitmap?, cost: Int, policy: String, age: Long)

    private external fun releaseDecoded()

    override fun onConfigurationChanged(newConfig: Configuration) = Unit
    override fun onLowMemory() = trim()
    override fun onTrimMemory(level: Int) {
        // A background app can stay alive for hours without a visible window.
        // Older systems also send foreground low-memory notifications.
        if (level >= ComponentCallbacks2.TRIM_MEMORY_UI_HIDDEN ||
            (Build.VERSION.SDK_INT < 34 && level >= ComponentCallbacks2.TRIM_MEMORY_RUNNING_LOW)) {
            trim()
        }
    }
    private fun trim() {
        if (Looper.myLooper() == main.looper) releaseDecoded()
        else main.post { releaseDecoded() }
    }

    @JvmStatic fun cancel(job: Long) {
        calls.remove(job)?.cancel()
        resources.remove(job)?.cancel(false)
    }

    @JvmStatic fun start(context: Context, job: Long, url: String, w: Int, h: Int, cover: Boolean) {
        if (!registered) {
            // Use the Application only. A cached picture can outlive its Activity.
            context.applicationContext.registerComponentCallbacks(this)
            registered = true
        }
        if (url.startsWith("rnkit-images/")) {
            val assets = context.applicationContext.assets
            resources[job] = decodes.submit {
                val image = try {
                    if (Build.VERSION.SDK_INT >= 28) {
                        sample(ImageDecoder.createSource(assets, url), w, h, cover)
                    } else {
                        assets.open(url).use { data ->
                            require(data.available() <= LIMIT)
                            decode(data.readBytes(), w, h, cover)
                        }
                    }
                } catch (_: Exception) { null }
                main.post {
                    if (resources.remove(job) != null) {
                        finish(job, image, image?.allocationByteCount ?: 0, "", 0)
                    } else {
                        image?.recycle()
                    }
                }
            }
            return
        }
        val http = client ?: OkHttpClient.Builder()
            .cache(Cache(context.applicationContext.cacheDir.resolve("rnkit-images"), 64L shl 20))
            .callTimeout(20, TimeUnit.SECONDS)
            .followSslRedirects(false)
            // An app without the INTERNET permission gets a SecurityException
            // from the lookup of the host. OkHttp passes on only an
            // IOException: anything else would end the app.
            .addInterceptor { chain ->
                try {
                    chain.proceed(chain.request())
                } catch (e: SecurityException) {
                    android.util.Log.e("RNKit", "An image from the network needs the internet permission. " +
                        "Add `internet = true` under [package.metadata.rnkit.permissions] in Cargo.toml.")
                    throw IOException(e)
                }
            }
            .build().also { client = it }
        val request = try { Request.Builder().url(url).build() } catch (_: IllegalArgumentException) {
            finish(job, null, 0, "", 0)
            return
        }
        val call = http.newCall(request)
        calls[job] = call
        call.enqueue(object : Callback {
            fun done(image: Bitmap?, policy: String = "", age: Long = 0) {
                main.post {
                    if (calls.remove(job) === call)
                        finish(job, image, image?.allocationByteCount ?: 0, policy, age)
                }
            }
            override fun onFailure(call: Call, e: IOException) = done(null)
            override fun onResponse(call: Call, response: Response) {
                try {
                    response.use {
                        val body = it.body ?: return done(null)
                        if (!it.isSuccessful || body.contentLength() > LIMIT ||
                            body.source().request(LIMIT + 1) || call.isCanceled()) return done(null)
                        val data = body.bytes()
                        val age = maxOf(it.header("Age")?.toLongOrNull() ?: 0,
                            (System.currentTimeMillis() - it.receivedResponseAtMillis) / 1000)
                        done(decode(data,w,h,cover),it.header("Cache-Control").orEmpty(),age)
                    }
                } catch (_: Exception) { done(null) }
            }
        })
    }

    private fun size(x: Int, y: Int, w: Int, h: Int, cover: Boolean): Pair<Int, Int> {
        require(x > 0 && y > 0 && x.toLong() * y <= 100_000_000L)
        val sx = w.toDouble() / x
        val sy = h.toDouble() / y
        val scale = minOf(1.0, 4096.0 / maxOf(x,y), if (cover) maxOf(sx,sy) else minOf(sx,sy))
        return Pair(ceil(x*scale).toInt(), ceil(y*scale).toInt())
    }

    @android.annotation.TargetApi(28)
    private fun sample(source: ImageDecoder.Source, w: Int, h: Int, cover: Boolean): Bitmap =
        ImageDecoder.decodeBitmap(source) { decoder, info, _ ->
            val (tw, th) = size(info.size.width, info.size.height, w, h, cover)
            decoder.setTargetSize(tw, th)
            decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
        }

    private fun decode(data: ByteArray, w: Int, h: Int, cover: Boolean): Bitmap? {
        if (Build.VERSION.SDK_INT >= 28) {
            return sample(ImageDecoder.createSource(ByteBuffer.wrap(data)), w, h, cover)
        }
        val opts = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(data,0,data.size,opts)
        val exif = runCatching { ExifInterface(ByteArrayInputStream(data)) }.getOrNull()
        val orientation = exif?.getAttributeInt(ExifInterface.TAG_ORIENTATION, 1)
        val angle = when (orientation) {
            ExifInterface.ORIENTATION_ROTATE_90, ExifInterface.ORIENTATION_TRANSVERSE -> 90
            ExifInterface.ORIENTATION_ROTATE_180, ExifInterface.ORIENTATION_FLIP_VERTICAL -> 180
            ExifInterface.ORIENTATION_ROTATE_270, ExifInterface.ORIENTATION_TRANSPOSE -> 270
            else -> 0
        }
        val flipped = orientation == ExifInterface.ORIENTATION_FLIP_HORIZONTAL ||
            orientation == ExifInterface.ORIENTATION_FLIP_VERTICAL ||
            orientation == ExifInterface.ORIENTATION_TRANSPOSE ||
            orientation == ExifInterface.ORIENTATION_TRANSVERSE
        val rotate = angle % 180 != 0
        val (tw, th) = if (rotate) size(opts.outHeight, opts.outWidth, w, h, cover)
            else size(opts.outWidth, opts.outHeight, w, h, cover)
        opts.inJustDecodeBounds = false
        val ratio = opts.outWidth / if (rotate) th else tw
        opts.inSampleSize = Integer.highestOneBit(maxOf(1,ratio))
        val raw = BitmapFactory.decodeByteArray(data,0,data.size,opts) ?: return null
        val matrix = Matrix().apply {
            if (flipped) postScale(-1f,1f)
            postRotate(angle.toFloat())
            postScale(tw.toFloat()/(if (rotate) raw.height else raw.width),
                th.toFloat()/(if (rotate) raw.width else raw.height))
        }
        return Bitmap.createBitmap(raw,0,0,raw.width,raw.height,matrix,true)
    }
}
