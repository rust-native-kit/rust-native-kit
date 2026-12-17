import Foundation
import ImageIO
import QuartzCore
#if os(macOS)
import AppKit
typealias View = NSView
typealias Collection = NSCollectionView
typealias Layout = NSCollectionViewLayout
typealias Attributes = NSCollectionViewLayoutAttributes
typealias Source = NSCollectionViewDataSource
typealias Stack = NSStackView
typealias Label = NSTextField
typealias Button = NSButton
let cellID = NSUserInterfaceItemIdentifier("Photo")
#else
import UIKit
typealias View = UIView
typealias Collection = UICollectionView
typealias Layout = UICollectionViewLayout
typealias Attributes = UICollectionViewLayoutAttributes
typealias Source = UICollectionViewDataSource
typealias Stack = UIStackView
typealias Label = UILabel
typealias Button = UIButton
let cellID = "Photo"
#endif

extension View {
    func find<T:View>(_ type:T.Type) -> T? {
        if let v=self as? T { return v }
        for child in subviews {
            if let v=child.find(type) {return v}
        }
        return nil
    }
}

// The reference uses fixed-height layout and rebinds persistent native controls.
final class Positions: Layout {
    override var collectionViewContentSize: CGSize { CGSize(width:300, height:8400000) }
    override func layoutAttributesForItem(at path:IndexPath) -> Attributes? {
        #if os(macOS)
        let a=Attributes(forItemWith:path)
        #else
        let a=Attributes(forCellWith:path)
        #endif
        a.frame=CGRect(x:0,y:path.item*84,width:300,height:84)
        return a
    }
    func visible(_ rect:CGRect)->[Attributes] {
        let start=max(0,Int(rect.minY/84)), end=min(100000,Int(ceil(rect.maxY/84)))
        if start>=end { return [] }
        return (start..<end).compactMap { layoutAttributesForItem(at:IndexPath(item:$0,section:0)) }
    }
    #if os(macOS)
    override func layoutAttributesForElements(in rect:CGRect) -> [Attributes] { visible(rect) }
    #else
    override func layoutAttributesForElements(in rect:CGRect) -> [Attributes]? { visible(rect) }
    #endif
}

#if os(macOS)
final class Item:NSCollectionViewItem {
    lazy var fields=Fields(view)
    override func loadView() {view=NSView()}
}
#else
final class Item:UICollectionViewCell {
    lazy var fields=Fields(contentView)
    // Diagnostic control. Recreate only the internal controls of a recycled
    // UIKit cell, leaving the data, image loader and layout unchanged.
    private static let rebuild = CommandLine.arguments.contains("rebuild")
    override func prepareForReuse() {
        super.prepareForReuse()
        if Self.rebuild {
            contentView.subviews.forEach { $0.removeFromSuperview() }
            fields=Fields(contentView)
        }
    }
}
#endif

@MainActor func stack(_ items:[View], horizontal:Bool, gap:CGFloat) -> Stack {
    #if os(macOS)
    let s=Stack(views:items)
    s.orientation=horizontal ? .horizontal : .vertical
    s.alignment=horizontal ? .centerY : .centerX
    #else
    let s=Stack(arrangedSubviews:items)
    s.axis=horizontal ? .horizontal : .vertical
    s.alignment = .center
    #endif
    s.spacing=gap
    return s
}

@MainActor func center(_ child:View, in parent:View) {
    child.translatesAutoresizingMaskIntoConstraints=false
    parent.addSubview(child)
    NSLayoutConstraint.activate([child.centerXAnchor.constraint(equalTo:parent.centerXAnchor),
                                 child.centerYAnchor.constraint(equalTo:parent.centerYAnchor)])
}

@MainActor func label(_ name:String) -> Label {
    #if os(macOS)
    let v=Label(labelWithString:name)
    #else
    let v=Label()
    v.text=name
    #endif
    v.font = .systemFont(ofSize:17)
    v.alignmentForTrial()
    return v
}
extension Label {
    func alignmentForTrial(){
        #if os(macOS)
        alignment = .center
        #else
        textAlignment = .center
        #endif
    }
    func setLabel(_ s:String) {
        #if os(macOS)
        stringValue=s
        #else
        text=s
        #endif
    }
}
@MainActor func button(_ name:String) -> Button {
    let pick=name=="Pick"
    #if os(macOS)
    let v=Button(title:name,target:nil,action:nil)
    if pick {
        v.isBordered=false
        v.wantsLayer=true
        v.layer?.cornerRadius=14
        v.layer?.backgroundColor=NSColor(srgbRed:47/255,green:85/255,blue:230/255,alpha:1).cgColor
        v.contentTintColor = .white
    }
    #else
    let v=Button(type:.system)
    v.setTitle(name,for:.normal)
    if pick {
        v.setTitleColor(.white,for:.normal)
        v.layer.cornerRadius=14
        v.backgroundColor=UIColor(red:47/255,green:85/255,blue:230/255,alpha:1)
    }
    #endif
    v.widthAnchor.constraint(greaterThanOrEqualToConstant:pick ? 64 : 48).isActive=true
    v.heightAnchor.constraint(greaterThanOrEqualToConstant:48).isActive=true
    return v
}

@MainActor final class Fields:NSObject {
    let name=label(""), album=label("Album"), pick=button("Pick")
    weak var feed:Feed?
    var index = -1
    #if os(macOS)
    let photo=NSView()
    #else
    let photo=UIImageView()
    #endif
    init(_ parent:View) {
        super.init()
        #if os(macOS)
        photo.wantsLayer=true
        photo.layer?.contentsGravity = .resizeAspectFill
        photo.layer?.masksToBounds=true
        photo.setAccessibilityElement(true)
        pick.target=self
        pick.action=#selector(choose)
        #else
        photo.contentMode = .scaleAspectFill
        photo.clipsToBounds=true
        photo.isAccessibilityElement=true
        pick.addTarget(self,action:#selector(choose),for:.touchUpInside)
        #endif
        photo.widthAnchor.constraint(equalToConstant:84).isActive=true
        photo.heightAnchor.constraint(equalToConstant:64).isActive=true
        name.widthAnchor.constraint(greaterThanOrEqualToConstant:108).isActive=true
        let details=stack([name,album],horizontal:false,gap:4)
        center(stack([photo,details,pick],horizontal:true,gap:10),in:parent)
    }
    @objc func choose(){feed?.select(index)}
    func display(_ value:CGImage?) {
        #if os(macOS)
        photo.layer?.contents=value
        #else
        photo.image=value.map{UIImage(cgImage:$0)}
        #endif
    }
}

@MainActor final class Feed:NSObject, Source {
    let nonce=UUID().uuidString
    let status=label("100,000 photos")
    var selected = -1
    var cache=[Int:CGImage]()
    var pending=[Int:[(CGImage)->Void]]()
    let ids=Array(0..<100000)
    #if os(macOS)
    let rows=Collection()
    let scroll=NSScrollView()
    #else
    let rows=Collection(frame:CGRect(x:0,y:0,width:300,height:336),collectionViewLayout:Positions())
    #endif
    func mount(_ root:View) {
        #if os(macOS)
        rows.frame=CGRect(x:0,y:0,width:300,height:8400000)
        rows.collectionViewLayout=Positions()
        rows.register(Item.self,forItemWithIdentifier:cellID)
        rows.backgroundColors=[.clear]
        scroll.hasVerticalScroller=true
        scroll.drawsBackground=false
        scroll.documentView=rows
        let viewport=scroll
        #else
        rows.backgroundColor = .clear
        rows.contentInsetAdjustmentBehavior = .never
        rows.register(Item.self,forCellWithReuseIdentifier:cellID)
        let viewport=rows
        #endif
        rows.dataSource=self
        viewport.widthAnchor.constraint(equalToConstant:300).isActive=true
        viewport.heightAnchor.constraint(equalToConstant:336).isActive=true
        let actions=stack(["Swap","Mid","End","Back"].map(button),horizontal:true,gap:8)
        center(stack([viewport,actions,status],horizontal:false,gap:10),in:root)
    }
    func select(_ i:Int) {
        selected=i
        status.setLabel("Selected \(i)")
        #if os(macOS)
        let visible=rows.visibleItems()
        #else
        let visible=rows.visibleCells
        #endif
        for case let cell as Item in visible {
            cell.fields.album.setLabel(cell.fields.index==i ? "Selected" : "Album")
        }
    }
    func bind(_ cell:Item,_ i:Int) {
        let f=cell.fields, id=ids[i], k=id/2%16
        f.feed=self
        f.index=id
        f.name.setLabel("Photo \(id)")
        f.album.setLabel(selected==id ? "Selected":"Album")
        #if os(macOS)
        f.photo.setAccessibilityLabel("Photo \(id)")
        let scale=NSScreen.main?.backingScaleFactor ?? 2
        #else
        f.photo.accessibilityLabel="Photo \(id)"
        let scale=rows.traitCollection.displayScale
        #endif
        f.display(cache[k])
        if cache[k] != nil {return}
        pending[k,default:[]].append { [weak f] image in
            if f?.index==id {f?.display(image)}
        }
        if pending[k]!.count>1 {return}
        let url=URL(string:"http://127.0.0.1:18637/photo/\(k).png?native=\(nonce)")!
        let maxEdge=Int(ceil(96*scale))
        URLSession.shared.dataTask(with:url) { [weak self] data,_,_ in
            guard let data, let src=CGImageSourceCreateWithData(data as CFData,nil),
                  let thumb=CGImageSourceCreateThumbnailAtIndex(src,0,[
                    kCGImageSourceCreateThumbnailFromImageAlways:true,kCGImageSourceCreateThumbnailWithTransform:true,
                    kCGImageSourceShouldCacheImmediately:true,kCGImageSourceThumbnailMaxPixelSize:maxEdge] as CFDictionary)
            else {return}
            DispatchQueue.main.async {
                self?.cache[k]=thumb
                self?.pending.removeValue(forKey:k)?.forEach{$0(thumb)}
            }
        }.resume()
    }
    #if os(macOS)
    func collectionView(_ c:Collection,numberOfItemsInSection section:Int)->Int {ids.count}
    func collectionView(_ c:Collection,itemForRepresentedObjectAt path:IndexPath)->NSCollectionViewItem {
        let cell=c.makeItem(withIdentifier:cellID,for:path) as! Item
        bind(cell,path.item)
        return cell
    }
    #else
    func collectionView(_ c:Collection,numberOfItemsInSection section:Int)->Int {ids.count}
    func collectionView(_ c:Collection,cellForItemAt path:IndexPath)->UICollectionViewCell {
        let cell=c.dequeueReusableCell(withReuseIdentifier:cellID,for:path) as! Item
        bind(cell,path.item)
        return cell
    }
    #endif
}
