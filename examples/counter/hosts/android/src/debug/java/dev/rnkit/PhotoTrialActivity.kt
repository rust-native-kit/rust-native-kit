package dev.rnkit

import android.app.Activity
import android.content.Context
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.BitmapDrawable
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.system.Os
import android.system.OsConstants
import android.view.*
import android.widget.*
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import okhttp3.*
import org.json.JSONObject
import org.json.JSONArray
import java.io.File
import java.io.IOException
import java.nio.ByteBuffer
import java.lang.ref.WeakReference
import kotlin.math.ceil
import kotlin.math.roundToInt

private fun Context.dp(n:Int) = (n * resources.displayMetrics.density).roundToInt()
private fun now() = System.nanoTime()/1e6
private val pageSize = Os.sysconf(OsConstants._SC_PAGESIZE)
private fun rss() = File("/proc/self/statm").readText().split(' ')[1].toDouble()*pageSize/1048576
private fun Context.stack(axis:Int) = LinearLayout(this).apply { orientation=axis; gravity=Gravity.CENTER }
private fun Context.action(name:String) = Button(this).apply {
    text=name
    isAllCaps=false
    minWidth=dp(if(name=="Pick") 64 else 48)
    minHeight=dp(48)
    if(name=="Pick"){
        background=GradientDrawable().apply { setColor(0xff2f55e6.toInt());cornerRadius=dp(14).toFloat() }
        setTextColor(-1)
    }
}

private class PhotoRow(c:Context):RecyclerView.ViewHolder(FrameLayout(c)) {
    val photo=ImageView(c).apply {scaleType=ImageView.ScaleType.CENTER_CROP}
    val title=TextView(c).apply {minWidth=c.dp(108);gravity=Gravity.CENTER}
    val detail=TextView(c)
    val pick=c.action("Pick")
    init {
        val labels=c.stack(LinearLayout.VERTICAL).apply{
            addView(title)
            addView(detail,LinearLayout.LayoutParams(-2,-2).apply{topMargin=c.dp(4)})
        }
        val row=c.stack(LinearLayout.HORIZONTAL).apply{
            addView(photo,c.dp(84),c.dp(64))
            addView(labels,LinearLayout.LayoutParams(-2,-2).apply{marginStart=c.dp(10);marginEnd=c.dp(10)})
            addView(pick)
        }
        (itemView as FrameLayout).apply{
            layoutParams=RecyclerView.LayoutParams(-1,c.dp(84))
            addView(row,FrameLayout.LayoutParams(-2,-2,Gravity.CENTER))
        }
    }
}

// Direct Android reference. One request and one decoded bitmap per fixture URL.
private class PhotoAdapter(val context:Context, val status:TextView):RecyclerView.Adapter<PhotoRow>(){
    private val ids=LongArray(100000){it.toLong()}
    private val client=OkHttpClient()
    private val main=Handler(Looper.getMainLooper())
    private val cache=mutableMapOf<Int,Bitmap>()
    private val waiting=mutableMapOf<Int,MutableList<ImageView>>()
    private val nonce=System.nanoTime()
    private var chosen = -1
    init {setHasStableIds(true)}
    override fun getItemCount()=ids.size
    override fun getItemId(position:Int)=ids[position]
    override fun onCreateViewHolder(parent:ViewGroup,viewType:Int)=PhotoRow(context)
    override fun onBindViewHolder(holder:PhotoRow,position:Int) {
        val id=ids[position]
        holder.title.text="Photo $id"
        holder.detail.text=if(chosen==position)"Selected" else "Album"
        holder.pick.setOnClickListener {
            val old=chosen
            chosen=position
            status.text="Selected $id"
            if(old>=0)notifyItemChanged(old)
            notifyItemChanged(position)
        }
        val key=position/2%16
        val photo=holder.photo
        photo.contentDescription="Photo $id"
        photo.tag=key
        photo.setImageBitmap(cache[key])
        if(cache.containsKey(key))return
        val targets=waiting.getOrPut(key){mutableListOf()}
        targets.add(photo)
        if(targets.size>1)return
        val url="http://127.0.0.1:18637/photo/$key.png?native=$nonce"
        client.newCall(Request.Builder().url(url).build()).enqueue(object:Callback{
            override fun onFailure(call:Call,e:IOException){android.util.Log.e("RNKitTrial","download",e)}
            override fun onResponse(call:Call,response:Response){
                val bytes=response.use{check(it.isSuccessful);it.body!!.bytes()}
                val image=ImageDecoder.decodeBitmap(ImageDecoder.createSource(ByteBuffer.wrap(bytes))) { d,info,_ ->
                    val scale=maxOf(context.dp(84).toDouble()/info.size.width,context.dp(64).toDouble()/info.size.height)
                    d.setTargetSize(ceil(info.size.width*scale).toInt(),ceil(info.size.height*scale).toInt())
                    d.allocator=ImageDecoder.ALLOCATOR_SOFTWARE
                }
                main.post{
                    cache[key]=image
                    waiting.remove(key)?.forEach{if(it.tag==key)it.setImageBitmap(image)}
                }
            }
        })
    }
}

class PhotoTrialActivity:Activity(),Choreographer.FrameCallback {
    private val result=JSONObject()
    private lateinit var root:FrameLayout
    private var owner:Host?=null
    private var list:RecyclerView?=null
    private val times=ArrayList<Double>(96)
    private var pass=0
    private var began=0.0
    private var prev=0.0
    private var cpu=0L
    private var peak=0.0
    private var until=0.0
    private var lastOffset=0
    private val main=Handler(Looper.getMainLooper())
    private val choreographer get()=Choreographer.getInstance()
    override fun onCreate(state:Bundle?) {
        super.onCreate(state)
        check(Build.VERSION.SDK_INT>=28)
        root=FrameLayout(this)
        setContentView(root)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        root.post {
            val engine=intent.getStringExtra("engine")!!
            require(engine=="rnkit"||engine=="native")
            result.put("engine",engine).put("startMiB",rss())
            mount(engine)
        }
    }

    private fun mount(engine: String) {
        began=now()
        if(engine=="rnkit") {
            owner=NativeCounterHost(root,0L,6)
            list=(root.getChildAt(0) as LinearLayout).getChildAt(0) as RecyclerView
        } else {
            val status=TextView(this).apply{text="100,000 photos"}
            val rows=RecyclerView(this).apply{
                layoutManager=LinearLayoutManager(context)
                itemAnimator=null
                adapter=PhotoAdapter(context,status)
            }
            val stack=stack(LinearLayout.VERTICAL)
            stack.addView(rows,dp(300),dp(336))
            val bar=stack(LinearLayout.HORIZONTAL)
            for(s in listOf("Swap","Mid","End","Back")) bar.addView(action(s))
            stack.addView(bar,LinearLayout.LayoutParams(-2,-2).apply{topMargin=dp(10);bottomMargin=dp(10)})
            stack.addView(status)
            root.addView(stack,FrameLayout.LayoutParams(-2,-2,Gravity.CENTER))
            list=rows
        }
        result.put("mountMs",now()-began)
        check(list!!.adapter!!.itemCount==100000)
        choreographer.postFrameCallback(this)
    }

    private fun ready(first:Int):Boolean {
        val layout=list!!.layoutManager!!
        return (first until first+4).all { i ->
            val cell=layout.findViewByPosition(i) as? FrameLayout ?:return@all false
            val row=cell.getChildAt(0) as? LinearLayout ?:return@all false
            val drawable=(row.getChildAt(0) as? ImageView)?.drawable
            (drawable as? BitmapDrawable)?.bitmap!=null
        }
    }
    // Diagnostic lifetime workload only. Never request a GC during frame trials.
    private external fun decodedBytes(): Long
    private val pressure by lazy {
        intent.getStringExtra("pressure")?.also { require(it.matches(Regex("[a-f0-9]{20}"))) }
    }

    private fun pressureFrame(token: String) {
        val bytes = decodedBytes()
        if (!result.has("before")) {
            if (ready(0) && bytes > 0) {
                result.put("before", bytes).put("token", token)
                File(filesDir,"pressure-ready").writeText(token)
            }
        } else if (bytes == 0L) {
            check(ready(0)) { "Dropped an onscreen image on memory pressure" }
            result.put("after", bytes).put("visible", true)
            val tmp = File(filesDir, "pressure.tmp")
            tmp.writeText(result.toString())
            check(tmp.renameTo(File(filesDir, "pressure.json")))
            finish()
            return
        }
        choreographer.postFrameCallback(this)
    }

    private val cycles = JSONArray()
    private val repetition by lazy {
        intent.getStringExtra("cycles")?.also { require(it.matches(Regex("[a-f0-9]{20}"))) }
    }

    private fun repeatFrame(rows: RecyclerView) {
        val index = cycles.length()
        val early = index % 3 == 0
        if (rows.childCount == 0 || now() - began < 35 || (!early && !ready(0))) {
            choreographer.postFrameCallback(this)
            return
        }
        check(!early || !ready(0)) { "Expected an outstanding image request" }
        val tree = WeakReference(root.getChildAt(0))
        val collection = WeakReference(rows)
        val feed = WeakReference(rows.adapter)
        val sample = JSONObject().put("index", index).put("early", early)
            .put("openMs", now()-began).put("openPssMiB", android.os.Debug.getPss()/1024.0)
        list = null
        val close = now()
        release()
        sample.put("closeMs", now()-close)
        main.postDelayed({
            System.gc()
            System.runFinalization()
            System.gc()
            main.postDelayed({
                sample.put("root", tree.get() != null)
                    .put("collection", collection.get() != null)
                    .put("feed", feed.get() != null)
                    .put("pssMiB", android.os.Debug.getPss()/1024.0)
                    .put("rssMiB", rss())
                cycles.put(sample)
                if (cycles.length() == 36) {
                    result.put("samples", cycles).put("warmup", 6).put("token", repetition)
                    val tmp = File(filesDir, "cycles.tmp")
                    tmp.writeText(result.toString())
                    check(tmp.renameTo(File(filesDir, "cycles.json")))
                    finish()
                } else {
                    mount(result.getString("engine"))
                }
            }, 80)
        }, 650)
    }

    override fun doFrame(frameTimeNanos:Long) {
        val time=now()
        check(time-began<15000){"Trial timeout at $pass"}
        val rows=list?:return
        pressure?.let { return pressureFrame(it) }
        if (repetition != null) return repeatFrame(rows)
        if(prev==0.0 && pass==2 && ready(0)){
            val start=now()
            list=null
            release()
            result.put("closeMs",now()-start)
            main.postDelayed({
                result.put("afterMiB",rss())
                openFileOutput("trial.json",MODE_PRIVATE).use{it.write(result.toString().toByteArray())}
                finish()
            },500)
            return
        }
        choreographer.postFrameCallback(this)
        if(prev==0.0){
            if(pass==2||time<until||!ready(if(pass==0)0 else 32))return
            if(pass==0){
                check(time-began>=440){"The fixture should delay the first bitmap"}
                result.put("firstMs",time-began).put("readyMiB",rss())
                check(rows.height==dp(336))
            }
            peak=rss()
            cpu=Process.getElapsedCpuTime()
            times.clear()
        } else {
            times.add(time-prev)
            if(times.size%8==0)peak=maxOf(peak,rss())
        }
        if(times.size==96){
            result.put(if(pass==0)"down" else "up",JSONObject().put("frames",JSONArray(times))
                .put("cpuMs",Process.getElapsedCpuTime()-cpu).put("peakMiB",peak))
            val lm=rows.layoutManager as LinearLayoutManager
            check(lm.findFirstVisibleItemPosition()==if(pass==0)32 else 0)
            until=time+if(pass==0)250 else 0
            prev=0.0
            pass++
            return
        }
        prev=time
        val step=times.size+1
        val offset=((if(pass==0)step else 96-step)*dp(84)/3.0).roundToInt()
        rows.scrollBy(0,offset-lastOffset)
        lastOffset=offset
    }
    private fun release(){
        owner?.dispose()
        owner=null
        root.removeAllViews()
    }
    override fun onDestroy(){
        choreographer.removeFrameCallback(this)
        main.removeCallbacksAndMessages(null)
        release()
        super.onDestroy()
    }
}