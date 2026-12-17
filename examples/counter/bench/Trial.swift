import Foundation
import QuartzCore
#if os(macOS)
import AppKit
typealias Window = NSWindow
#else
import UIKit
typealias Window = UIWindow
#endif

func now() -> Double {CACurrentMediaTime()*1000}
func cpu() -> Double {
    var usage=rusage()
    precondition(getrusage(RUSAGE_SELF,&usage)==0)
    func ms(_ t:timeval)->Double{Double(t.tv_sec)*1000+Double(t.tv_usec)/1000}
    return ms(usage.ru_utime)+ms(usage.ru_stime)
}
func resident()->Double {
    var info=mach_task_basic_info()
    var count=mach_msg_type_number_t(MemoryLayout.size(ofValue:info)/4)
    let result=withUnsafeMutablePointer(to:&info) {
        $0.withMemoryRebound(to:integer_t.self,capacity:Int(count)){
            task_info(mach_task_self_,task_flavor_t(MACH_TASK_BASIC_INFO),$0,&count)
        }
    }
    precondition(result==KERN_SUCCESS)
    return Double(info.resident_size)/1048576
}

@MainActor final class Trial:NSObject {
    static let shared=Trial()
    let isKit=CommandLine.arguments.contains("rnkit")
    var key:UInt64=0
    var feed:Feed?
    var history:HistoryFeed?
    var window:Window!
    var rows:Collection!
    var link:CADisplayLink?
    var record=[String:Any]()
    var start=0.0, last=0.0, beginCPU=0.0, peak=0.0
    var frames=[Double]()
    var pass=0
    var until=0.0
    func mount(historyTrial: Bool = false) -> View {
        record["engine"]=isKit ? "rnkit":(CommandLine.arguments.contains("rebuild") ? "rebuild":"native")
        record["startMiB"]=resident()
        start=now()
        if isKit {key = historyTrial ? trial_open_history() : trial_open()}
        #if os(macOS)
        if isKit {
            window=Unmanaged<Window>.fromOpaque(trial_root(key)!).takeUnretainedValue()
        } else {
            window=Window(contentRect:CGRect(x:0,y:0,width:400,height:280),styleMask:[.titled,.closable,.resizable,.miniaturizable],backing:.buffered,defer:false)
            window.isReleasedWhenClosed=false
            window.center()
        }
        let root=window.contentView!
        #else
        let root=isKit ? Unmanaged<View>.fromOpaque(trial_root(key)!).takeUnretainedValue() : View()
        root.backgroundColor = .systemBackground
        let controller=UIViewController()
        controller.view=root
        window.rootViewController=controller
        #endif
        if !isKit && historyTrial {
            history = HistoryFeed()
            history!.mount(root)
        } else if !isKit {
            feed=Feed()
            feed!.mount(root)
        }
        #if os(macOS)
        window.setContentSize(CGSize(width:400,height:480))
        if CommandLine.arguments.contains("background") {
            window.orderBack(nil)
        } else {
            window.makeKeyAndOrderFront(nil)
        }
        root.layoutSubtreeIfNeeded()
        #else
        window.makeKeyAndVisible()
        root.layoutIfNeeded()
        #endif
        record["mountMs"]=now()-start
        rows=root.find(Collection.self)!
        precondition(rows.numberOfItems(inSection:0)==100000)
        return root
    }
    func startTrial() {
        if CommandLine.arguments.contains("history") {
            HistoryTrial.shared.start()
            return
        }
        if RepeatedScreens.enabled {
            RepeatedScreens.shared.start()
            return
        }
        #if os(macOS)
        let root = mount()
        #else
        _ = mount()
        #endif
        #if os(macOS)
        link=root.displayLink(target:self,selector:#selector(tick))
        #else
        link=CADisplayLink(target:self,selector:#selector(tick))
        #endif
        link!.preferredFrameRateRange=CAFrameRateRange(minimum:60,maximum:60,preferred:60)
        link!.add(to:.main,forMode:.common)
        DispatchQueue.main.asyncAfter(deadline:.now()+14){fatalError("Trial timeout")}
    }
    func ready(_ first:Int)->Bool{
        for i in first..<(first+4) {
            let path=IndexPath(item:i,section:0)
            #if os(macOS)
            guard let item=rows.item(at:path) else{return false}
            func hasImage(_ v:NSView)->Bool {
                if v.bounds.size==CGSize(width:84,height:64),v.layer?.contents != nil {return true}
                return v.subviews.contains(where:hasImage)
            }
            if !hasImage(item.view){return false}
            #else
            guard rows.cellForItem(at:path)?.contentView.find(UIImageView.self)?.image != nil else{return false}
            #endif
        }
        return true
    }
    @objc func tick(){
        let t=now()
        if last==0 {
            if t<until || !ready(pass==1 ? 32:0){return}
            if pass==2 {
                finish()
                return
            }
            if pass==0 {
                record["firstMs"]=t-start
                record["readyMiB"]=resident()
            }
            peak=resident()
            beginCPU=cpu()
            frames.removeAll(keepingCapacity:true)
        } else {
            frames.append(t-last)
            if frames.count%8==0 {peak=max(peak,resident())}
        }
        if frames.count==96 {
            record[pass==0 ? "down":"up"]=["frames":frames,"peakMiB":peak,"cpuMs":cpu()-beginCPU] as [String:Any]
            #if os(macOS)
            let y=rows.enclosingScrollView!.contentView.bounds.minY
            #else
            let y=rows.contentOffset.y
            #endif
            precondition(abs(y-(pass==0 ? 2688:0))<1)
            until=t+(pass==0 ? 250:0)
            pass+=1
            last=0
            return
        }
        last=t
        let step=frames.count+1
        let offset=CGPoint(x:0,y:(pass==0 ? step:96-step)*28)
        #if os(macOS)
        let scroll=rows.enclosingScrollView!
        scroll.contentView.scroll(to:offset)
        scroll.reflectScrolledClipView(scroll.contentView)
        #else
        rows.setContentOffset(offset,animated:false)
        #endif
    }
    func unmount(){
        rows=nil
        #if os(macOS)
        if !isKit {window.close()}
        #else
        window.isHidden=true
        window.rootViewController=nil
        #endif
        if isKit {trial_close(key)}
        feed=nil
        history=nil
        #if os(macOS)
        window=nil
        #else
        if !RepeatedScreens.enabled {window=nil}
        #endif
    }
    func finish(){
        link?.invalidate()
        link=nil
        let t=now()
        unmount()
        record["closeMs"]=now()-t
        DispatchQueue.main.asyncAfter(deadline:.now()+0.5){
            self.record["afterMiB"]=resident()
            let data=try! JSONSerialization.data(withJSONObject:self.record)
            print("TRIAL "+String(decoding:data,as:UTF8.self))
            fflush(stdout)
            exit(0)
        }
    }
}

#if os(macOS)
@main struct Main {
    @MainActor static func main(){
        let app=NSApplication.shared
        app.setActivationPolicy(CommandLine.arguments.contains("background") ? .accessory : .regular)
        DispatchQueue.main.async {Trial.shared.startTrial()}
        app.run()
    }
}
#else
@main final class App:UIResponder,UIApplicationDelegate {
    func application(_ application:UIApplication,configurationForConnecting session:UISceneSession,
                     options:UIScene.ConnectionOptions)->UISceneConfiguration {
        let value=UISceneConfiguration(name:nil,sessionRole:session.role)
        value.delegateClass=Scene.self
        return value
    }
}
final class Scene:UIResponder,UIWindowSceneDelegate {
    func scene(_ scene:UIScene,willConnectTo session:UISceneSession,options:UIScene.ConnectionOptions){
        Trial.shared.window=UIWindow(windowScene:scene as! UIWindowScene)
        Trial.shared.startTrial()
    }
}
#endif
