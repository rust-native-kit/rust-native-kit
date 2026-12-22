package dev.rnkit.store

import android.app.Activity
import android.os.Handler
import android.os.Looper
import com.android.billingclient.api.AcknowledgePurchaseParams
import com.android.billingclient.api.BillingClient
import com.android.billingclient.api.BillingClient.BillingResponseCode
import com.android.billingclient.api.BillingClient.ProductType
import com.android.billingclient.api.BillingClientStateListener
import com.android.billingclient.api.BillingFlowParams
import com.android.billingclient.api.BillingResult
import com.android.billingclient.api.ConsumeParams
import com.android.billingclient.api.PendingPurchasesParams
import com.android.billingclient.api.ProductDetails
import com.android.billingclient.api.Purchase
import com.android.billingclient.api.QueryProductDetailsParams
import com.android.billingclient.api.QueryPurchasesParams
import java.lang.ref.WeakReference
import java.util.function.BiConsumer
import org.json.JSONArray
import org.json.JSONObject

/** Rust sends each request as JSON with a number, and gets one answer for it. */
object RnkitStore {
    private class Refused(val result: BillingResult) : Exception()

    private val main = Handler(Looper.getMainLooper())
    private var activity = WeakReference<Activity>(null)
    private var client: BillingClient? = null
    private val connecting = ArrayDeque<(BillingResult) -> Unit>()
    /** The one payment sheet that can be open. */
    private var buying: ((Result<Any>) -> Unit)? = null
    private var listener: ((JSONObject) -> Unit)? = null

    fun install(activity: Activity): AutoCloseable {
        this.activity = WeakReference(activity)
        return AutoCloseable { if (this.activity.get() === activity) this.activity.clear() }
    }

    @JvmStatic fun send(number: String, text: String, reply: BiConsumer<String, String>) {
        main.post {
            val request = JSONObject(text)
            if (request.getString("ask") == "listen") {
                listener = { reply.accept("0", it.toString()) }
                // What an earlier run did not finish.
                owned { all -> all.getOrNull()?.filterNot { it.isAcknowledged }?.forEach { listener?.invoke(json(it)) } }
                return@post
            }
            val done = { answer: Result<Any> ->
                val out = answer.fold({ JSONObject().put("ok", it) }, { JSONObject().put("error", error(it)) })
                reply.accept(number, out.toString())
            }
            try {
                run(request, done)
            } catch (cause: Exception) {
                done(Result.failure(cause))
            }
        }
    }

    private fun run(request: JSONObject, done: (Result<Any>) -> Unit) {
        when (request.getString("ask")) {
            "products" -> {
                val ids = request.getJSONArray("ids").let { all -> List(all.length()) { all.getString(it) } }
                details(ids) { found -> done(found.map { all -> JSONArray(all.map(::json)) }) }
            }
            "purchase" -> purchase(request.getJSONObject("order")) { done(it) }
            // Google Play keeps its list up to date by itself.
            "purchases", "restore" -> owned { all -> done(all.map { JSONArray(it.map(::json)) }) }
            "finish" -> finish(request.getJSONObject("purchase"), request.getBoolean("consume"), done)
        }
    }

    /** Run with a connection. Later calls connect again by themselves. */
    private fun connected(run: (Result<BillingClient>) -> Unit) {
        val current = client ?: run {
            val context = activity.get()?.applicationContext
                ?: return run(Result.failure(IllegalStateException("the app is closed")))
            BillingClient.newBuilder(context)
                .setListener { result, purchases -> main.post { changed(result, purchases) } }
                .enablePendingPurchases(PendingPurchasesParams.newBuilder().enableOneTimeProducts().build())
                .enableAutoServiceReconnection()
                .build().also { client = it }
        }
        if (current.isReady) return run(Result.success(current))
        connecting.addLast { result ->
            run(if (result.responseCode == BillingResponseCode.OK) Result.success(current) else Result.failure(Refused(result)))
        }
        if (connecting.size > 1) return
        current.startConnection(object : BillingClientStateListener {
            override fun onBillingSetupFinished(result: BillingResult) {
                main.post { while (connecting.isNotEmpty()) connecting.removeFirst()(result) }
            }
            override fun onBillingServiceDisconnected() = Unit
        })
    }

    /** Google Play wants one question for each of the two types. */
    private fun details(ids: List<String>, done: (Result<List<ProductDetails>>) -> Unit) = connected { ready ->
        val client = ready.getOrElse { return@connected done(Result.failure(it)) }
        val found = mutableListOf<ProductDetails>()
        fun next(types: List<String>) {
            val type = types.firstOrNull()
                ?: return done(Result.success(found.sortedBy { ids.indexOf(it.productId) }))
            if (ids.isEmpty()) return done(Result.success(found))
            val list = ids.map {
                QueryProductDetailsParams.Product.newBuilder().setProductId(it).setProductType(type).build()
            }
            val query = QueryProductDetailsParams.newBuilder().setProductList(list).build()
            client.queryProductDetailsAsync(query) { result, answer ->
                main.post {
                    if (result.responseCode != BillingResponseCode.OK) return@post done(Result.failure(Refused(result)))
                    found += answer.productDetailsList
                    next(types.drop(1))
                }
            }
        }
        next(listOf(ProductType.INAPP, ProductType.SUBS))
    }

    private fun owned(done: (Result<List<Purchase>>) -> Unit) = connected { ready ->
        val client = ready.getOrElse { return@connected done(Result.failure(it)) }
        val found = mutableListOf<Purchase>()
        fun next(types: List<String>) {
            val type = types.firstOrNull() ?: return done(Result.success(found))
            val query = QueryPurchasesParams.newBuilder().setProductType(type).build()
            client.queryPurchasesAsync(query) { result, purchases ->
                main.post {
                    if (result.responseCode != BillingResponseCode.OK) return@post done(Result.failure(Refused(result)))
                    found += purchases
                    next(types.drop(1))
                }
            }
        }
        next(listOf(ProductType.INAPP, ProductType.SUBS))
    }

    private fun purchase(order: JSONObject, done: (Result<Any>) -> Unit) {
        val id = order.getString("product")
        details(listOf(id)) { found ->
            val product = found.getOrElse { return@details done(Result.failure(it)) }.firstOrNull()
                ?: return@details done(Result.failure(NoSuchElementException()))
            val screen = activity.get()
                ?: return@details done(Result.failure(IllegalStateException("the app is closed")))
            if (buying != null) return@details done(Result.failure(IllegalStateException("another purchase is open")))
            val item = BillingFlowParams.ProductDetailsParams.newBuilder().setProductDetails(product)
            // A subscription always needs an offer.
            val offer = order.text("offer") ?: product.subscriptionOfferDetails?.firstOrNull()?.offerToken
            if (offer != null) item.setOfferToken(offer)
            val flow = BillingFlowParams.newBuilder().setProductDetailsParamsList(listOf(item.build()))
            order.text("account")?.let(flow::setObfuscatedAccountId)
            buying = { done(it) }
            val result = connectedClient().launchBillingFlow(screen, flow.build())
            // On success the answer comes to the listener.
            if (result.responseCode != BillingResponseCode.OK) finishBuying(outcome(result, null))
        }
    }
    private fun connectedClient() = requireNotNull(client)

    private fun finishBuying(answer: Result<Any>): Boolean {
        val waiting = buying ?: return false
        buying = null
        waiting(answer)
        return true
    }
    private fun outcome(result: BillingResult, purchase: Purchase?): Result<Any> = when {
        result.responseCode == BillingResponseCode.USER_CANCELED -> Result.success("cancelled")
        result.responseCode != BillingResponseCode.OK -> Result.failure(Refused(result))
        purchase == null || pending(purchase) -> Result.success("pending")
        else -> Result.success(JSONObject().put("bought", json(purchase)))
    }

    private fun changed(result: BillingResult, purchases: List<Purchase>?) {
        finishBuying(outcome(result, purchases?.firstOrNull()))
        if (result.responseCode == BillingResponseCode.OK) purchases?.forEach { listener?.invoke(json(it)) }
    }

    private fun finish(purchase: JSONObject, consume: Boolean, done: (Result<Any>) -> Unit) = connected { ready ->
        val client = ready.getOrElse { return@connected done(Result.failure(it)) }
        val token = purchase.getString("id")
        val answer = { result: BillingResult ->
            done(if (result.responseCode == BillingResponseCode.OK) Result.success(JSONObject.NULL) else Result.failure(Refused(result)))
        }
        if (consume) {
            client.consumeAsync(ConsumeParams.newBuilder().setPurchaseToken(token).build()) { result, _ -> answer(result) }
        } else {
            client.acknowledgePurchase(AcknowledgePurchaseParams.newBuilder().setPurchaseToken(token).build()) { answer(it) }
        }
    }

    private fun JSONObject.text(name: String) = if (isNull(name)) null else getString(name)
    private fun pending(purchase: Purchase) = purchase.purchaseState != Purchase.PurchaseState.PURCHASED

    private fun json(product: ProductDetails): JSONObject {
        val subscription = product.productType == ProductType.SUBS
        // The last phase is the one that stays after a trial.
        val offers = product.subscriptionOfferDetails.orEmpty().map { it to it.pricingPhases.pricingPhaseList.last() }
        val once = product.oneTimePurchaseOfferDetails
        val phase = offers.firstOrNull()?.second
        return JSONObject()
            .put("id", product.productId)
            .put("kind", if (subscription) "subscription" else "one_time")
            .put("title", product.name)
            .put("description", product.description)
            .put("price", phase?.formattedPrice ?: once?.formattedPrice.orEmpty())
            .put("currency", phase?.priceCurrencyCode ?: once?.priceCurrencyCode)
            .put("period", phase?.billingPeriod)
            .put("offers", JSONArray(offers.map { (offer, phase) ->
                JSONObject()
                    .put("id", listOfNotNull(offer.basePlanId, offer.offerId).joinToString("/"))
                    .put("token", offer.offerToken)
                    .put("price", phase.formattedPrice)
                    .put("period", phase.billingPeriod)
            }))
    }
    private fun json(purchase: Purchase) = JSONObject()
        .put("product", purchase.productsList.firstOrNull()?.productId.orEmpty())
        .put("id", purchase.purchaseToken)
        .put("pending", pending(purchase))
        .put("finished", purchase.isAcknowledged)
        .put("proof", JSONObject()
            .put("store", "google_play")
            .put("token", purchase.purchaseToken)
            .put("purchase", purchase.originalJson)
            .put("signature", purchase.signature))

    private fun error(cause: Throwable): Any {
        if (cause is NoSuchElementException) return "unknown_product"
        val result = (cause as? Refused)?.result
        return when (result?.responseCode) {
            BillingResponseCode.BILLING_UNAVAILABLE, BillingResponseCode.FEATURE_NOT_SUPPORTED -> "unsupported"
            BillingResponseCode.NETWORK_ERROR, BillingResponseCode.SERVICE_UNAVAILABLE,
            BillingResponseCode.SERVICE_DISCONNECTED -> "network"
            BillingResponseCode.ITEM_UNAVAILABLE -> "unknown_product"
            BillingResponseCode.ITEM_ALREADY_OWNED -> "owned"
            else -> JSONObject().put("failed", result?.let { "${it.responseCode} ${it.debugMessage}" } ?: cause.toString())
        }
    }
}
