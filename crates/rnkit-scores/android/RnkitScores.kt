package dev.rnkit.scores

import android.app.Activity
import android.content.Intent
import android.os.Handler
import android.os.Looper
import com.google.android.gms.common.api.ApiException
import com.google.android.gms.common.api.CommonStatusCodes
import com.google.android.gms.games.GamesClientStatusCodes
import com.google.android.gms.games.PlayGames
import com.google.android.gms.games.PlayGamesSdk
import com.google.android.gms.games.leaderboard.LeaderboardVariant
import com.google.android.gms.tasks.Task
import java.lang.ref.WeakReference
import java.util.function.BiConsumer
import org.json.JSONArray
import org.json.JSONObject

/** Rust sends each request as JSON with a number, and gets one answer for it. */
object RnkitScores {
    private class SignedOut : Exception()
    private class Unsupported : Exception()

    private const val GAME = "com.google.android.gms.games.APP_ID"
    private val main = Handler(Looper.getMainLooper())
    private var activity = WeakReference<Activity>(null)
    private var ready = false

    fun install(activity: Activity): AutoCloseable {
        this.activity = WeakReference(activity)
        // Google Play Games stops an app that does not name its game.
        val info = activity.packageManager.getApplicationInfo(
            activity.packageName, android.content.pm.PackageManager.GET_META_DATA)
        if (!ready && info.metaData?.getString(GAME) != null) {
            PlayGamesSdk.initialize(activity.applicationContext)
            ready = true
        }
        return AutoCloseable { if (this.activity.get() === activity) this.activity.clear() }
    }

    @JvmStatic fun send(number: String, text: String, reply: BiConsumer<String, String>) {
        main.post {
            val done = { answer: Result<Any> ->
                val out = answer.fold({ JSONObject().put("ok", it) }, { JSONObject().put("error", error(it)) })
                reply.accept(number, out.toString())
            }
            try {
                val screen = activity.get() ?: throw IllegalStateException("the app is closed")
                if (!ready) throw Unsupported()
                run(screen, JSONObject(text), done)
            } catch (cause: Exception) {
                done(Result.failure(cause))
            }
        }
    }

    private fun run(screen: Activity, request: JSONObject, done: (Result<Any>) -> Unit) {
        val id = if (request.isNull("id")) null else request.getString("id")
        val scores = PlayGames.getLeaderboardsClient(screen)
        val achievements = PlayGames.getAchievementsClient(screen)
        when (request.getString("ask")) {
            "sign_in" -> signIn(screen, done)
            "submit" -> scores.submitScoreImmediate(id!!, request.getLong("score")).then(done) { JSONObject.NULL }
            "top" -> {
                val me = PlayGames.getPlayersClient(screen).currentPlayerId
                me.addOnCompleteListener(screen) { mine ->
                    val player = if (mine.isSuccessful) mine.result else null
                    scores.loadTopScores(id!!, LeaderboardVariant.TIME_SPAN_ALL_TIME,
                        LeaderboardVariant.COLLECTION_PUBLIC, request.getInt("count")).then(done) { data ->
                        val all = data.get() ?: return@then JSONArray()
                        try {
                            JSONArray(all.scores.map { line ->
                                JSONObject()
                                    .put("rank", line.rank)
                                    .put("name", line.scoreHolderDisplayName)
                                    .put("score", line.rawScore)
                                    .put("text", line.displayScore)
                                    .put("me", player != null && line.scoreHolder?.playerId == player)
                            })
                        } finally {
                            all.release()
                        }
                    }
                }
            }
            "achieve" -> {
                val percent = request.getInt("percent")
                when {
                    percent >= 100 -> achievements.unlockImmediate(id!!).then({ answer ->
                        val code = (answer.exceptionOrNull() as? ApiException)?.statusCode
                        done(if (code == GamesClientStatusCodes.ACHIEVEMENT_UNLOCKED) Result.success(JSONObject.NULL) else answer)
                    }) { JSONObject.NULL }
                    percent > 0 -> achievements.setStepsImmediate(id!!, percent).then(done) { JSONObject.NULL }
                    else -> done(Result.success(JSONObject.NULL))
                }
            }
            "show" -> {
                val page = if (id == null) achievements.achievementsIntent else scores.getLeaderboardIntent(id)
                page.then(done) { intent: Intent ->
                    // The pages of Google want to know who opened them.
                    @Suppress("DEPRECATION") screen.startActivityForResult(intent, 9021)
                    JSONObject.NULL
                }
            }
        }
    }

    private fun signIn(screen: Activity, done: (Result<Any>) -> Unit) {
        val client = PlayGames.getGamesSignInClient(screen)
        val player = {
            PlayGames.getPlayersClient(screen).currentPlayer.then(done) {
                JSONObject().put("id", it.playerId).put("name", it.displayName)
            }
        }
        client.isAuthenticated.addOnCompleteListener(screen) { before ->
            if (before.isSuccessful && before.result.isAuthenticated) return@addOnCompleteListener player()
            client.signIn().addOnCompleteListener(screen) { after ->
                when {
                    !after.isSuccessful -> done(Result.failure(after.exception ?: SignedOut()))
                    after.result.isAuthenticated -> player()
                    else -> done(Result.failure(SignedOut()))
                }
            }
        }
    }

    private fun <T> Task<T>.then(done: (Result<Any>) -> Unit, map: (T) -> Any) {
        addOnCompleteListener { task ->
            main.post {
                done(if (task.isSuccessful) runCatching { map(task.result) }
                     else Result.failure(task.exception ?: SignedOut()))
            }
        }
    }

    private fun error(cause: Throwable): Any {
        if (cause is SignedOut) return "signed_out"
        if (cause is Unsupported) return "unsupported"
        return when ((cause as? ApiException)?.statusCode) {
            CommonStatusCodes.SIGN_IN_REQUIRED, GamesClientStatusCodes.CONSENT_REQUIRED -> "signed_out"
            CommonStatusCodes.NETWORK_ERROR, GamesClientStatusCodes.NETWORK_ERROR_NO_DATA,
            GamesClientStatusCodes.NETWORK_ERROR_OPERATION_FAILED -> "network"
            GamesClientStatusCodes.ACHIEVEMENT_UNKNOWN -> "unknown"
            GamesClientStatusCodes.APP_MISCONFIGURED, GamesClientStatusCodes.GAME_NOT_FOUND ->
                JSONObject().put("failed", "the Play Console does not know this game with this signature")
            else -> JSONObject().put("failed", cause.toString())
        }
    }
}
