// AppKit and UIKit own scrolling, cell reuse, input and accessibility.
// Ask Rust only for the requested range and the rows that need binding.
#if os(macOS)
import AppKit
private typealias BaseView = NSView
private typealias BaseLayout = NSCollectionViewLayout
private typealias Attributes = NSCollectionViewLayoutAttributes
private typealias DataSource = NSCollectionViewDataSource
private let cellID = NSUserInterfaceItemIdentifier("RNKitRow")
#else
import UIKit
private typealias BaseView = UIView
private typealias BaseLayout = UICollectionViewLayout
private typealias Attributes = UICollectionViewLayoutAttributes
private typealias DataSource = UICollectionViewDataSource
private let cellID = "RNKitRow"
#endif

private final class ListLayout: BaseLayout {
    var token: UInt64 = 0
    var width: CGFloat = 1
    var count = 0
    var anchor: CGPoint?
    override func targetContentOffset(forProposedContentOffset proposedContentOffset: CGPoint) -> CGPoint {
        anchor ?? proposedContentOffset
    }
    func top(_ i: Int) -> CGFloat { CGFloat(rnkit_list_top(token, Int32(i))) }
    override var collectionViewContentSize: CGSize { CGSize(width: width, height: top(count)) }
    override func layoutAttributesForItem(at path: IndexPath) -> Attributes? {
        guard path.item < count else { return nil }
        #if os(macOS)
        let a = Attributes(forItemWith: path)
        #else
        let a = Attributes(forCellWith: path)
        #endif
        let y = top(path.item)
        a.frame = CGRect(x: 0, y: y, width: width, height: top(path.item+1) - y)
        return a
    }
    func range(_ rect: CGRect) -> [Attributes] {
        let extent = top(count)
        guard extent > 0, rect.minY < extent && rect.maxY > 0 else { return [] }
        var i = Int(rnkit_list_at(token, Int64(max(0,rect.minY))))
        var result = [Attributes]()
        while i < count && top(i) < rect.maxY {
            if let a = layoutAttributesForItem(at: IndexPath(item: i, section: 0)) { result.append(a) }
            i += 1
        }
        return result
    }
    #if os(macOS)
    override func layoutAttributesForElements(in rect: CGRect) -> [Attributes] { range(rect) }
    #else
    override func layoutAttributesForElements(in rect: CGRect) -> [Attributes]? { range(rect) }
    #endif
}

public typealias BindRow = @convention(c) (UInt64, Int32, UnsafeMutableRawPointer) -> UInt64

// Never let a delayed callback from an old item address a reused cell.
private final class RowBinding {
    var token: UInt64 = 0
    var slot: UInt64 = 0
    func release() {
        let old = slot
        slot = 0
        if old != 0 { rnkit_list_recycle(token, old) }
    }
    deinit { release() }
}

#if os(macOS)
private final class Row: NSCollectionViewItem {
    var binding: RowBinding?
    override func prepareForReuse() {
        super.prepareForReuse()
        binding?.release()
    }
    override func loadView() {
        view = NSView()
    }
    func showText(_ value: String) {
        if let label = textField {
            label.stringValue = value
            return
        }
        let label = NSTextField(labelWithString: value)
        label.lineBreakMode = .byTruncatingTail
        label.maximumNumberOfLines = 1
        view.addSubview(label)
        textField = label
    }
    override func viewDidLayout() {
        super.viewDidLayout()
        textField?.frame = NSRect(x:0,y:(view.bounds.height-22)/2,width:view.bounds.width,height:22)
    }
}
#else
/// A press shows at once. A pan that starts over a control still scrolls.
private final class Rows: UICollectionView {
    override func touchesShouldCancel(in view: UIView) -> Bool {
        (view is UIControl && !(view is UISlider)) || super.touchesShouldCancel(in: view)
    }
}
private final class Row: UICollectionViewCell {
    var binding: RowBinding?
    override func prepareForReuse() {
        super.prepareForReuse()
        binding?.release()
    }
    private var label: UILabel?
    func showText(_ value: String) {
        if label == nil {
            let field = UILabel(frame: contentView.bounds)
            field.font = .preferredFont(forTextStyle: .body)
            field.adjustsFontForContentSizeCategory = true
            field.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            contentView.addSubview(field)
            label = field
        }
        label?.text = value
    }
}
#endif

private final class ListHost: BaseView, DataSource {
    let positions = ListLayout()
    let openRow: BindRow?
    let size: CGSize
    override var intrinsicContentSize: CGSize { size }
    #if os(macOS)
    let scroll = NSScrollView()
    let rows = NSCollectionView()
    // AppKit ends display when the whole tab leaves its window. These views
    // are still on the retained page. Keep only this viewport, independently
    // of the collection's item reuse queue, until the next presentation.
    private var leavingWindow = false
    private var pendingOffset: CGFloat?
    private var suspended: [UInt64:(NSView,RowBinding)] = [:]
    private var presentation = 0

    override func viewWillMove(toWindow next: NSWindow?) {
        leavingWindow = next == nil
        presentation &+= 1
        if next != nil, let offset = pendingOffset {
            pendingOffset = nil
            reload(at: CGPoint(x: 0, y: offset))
        }
        super.viewWillMove(toWindow: next)
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard window != nil, !suspended.isEmpty else { return }
        let current = presentation
        DispatchQueue.main.async { [weak self] in
            guard let self, self.presentation == current else { return }
            self.rows.layoutSubtreeIfNeeded()
            self.suspended.removeAll()
        }
    }

    var y: CGFloat { scroll.contentView.bounds.minY }
    #else
    let rows: UICollectionView
    var y: CGFloat { rows.contentOffset.y }
    #endif
    init(_ token: UInt64, _ w: UInt16, _ h: UInt16, _ bind: BindRow?) {
        openRow = bind
        size = CGSize(width: Int(w), height: Int(h))
        positions.token = token
        positions.count = Int(rnkit_list_count(token))
        positions.width = size.width
        let rect = CGRect(origin:.zero, size:size)
        #if os(macOS)
        super.init(frame:rect)
        scroll.frame = bounds
        scroll.autoresizingMask = [.width,.height]
        scroll.hasVerticalScroller = true
        scroll.drawsBackground = false
        rows.backgroundColors = [.clear]
        rows.collectionViewLayout = positions
        rows.frame = CGRect(origin:.zero,size:positions.collectionViewContentSize)
        rows.register(Row.self, forItemWithIdentifier:cellID)
        rows.dataSource = self
        rows.delegate = self
        scroll.documentView = rows
        addSubview(scroll)
        #else
        rows = Rows(frame:rect, collectionViewLayout:positions)
        rows.delaysContentTouches = false
        super.init(frame:rect)
        rows.autoresizingMask = [.flexibleWidth,.flexibleHeight]
        rows.backgroundColor = .clear
        rows.contentInsetAdjustmentBehavior = .never
        rows.register(Row.self, forCellWithReuseIdentifier:cellID)
        rows.dataSource = self
        rows.delegate = self
        addSubview(rows)
        #endif
    }
    required init?(coder:NSCoder){ fatalError() }
    // The requested size is intrinsic. A stack can allocate more room,
    // and native split views, scrollbars or the keyboard can change it.
    #if os(macOS)
    override func layout() {
        super.layout()
        let width = scroll.contentView.bounds.width
        guard width > 0, width != positions.width else { return }
        positions.width = width
        positions.invalidateLayout()
        rows.setFrameSize(positions.collectionViewContentSize)
    }
    #else
    override func layoutSubviews() {
        super.layoutSubviews()
        let width = rows.bounds.width
        guard width > 0, width != positions.width else { return }
        positions.width = width
        positions.invalidateLayout()
    }
    #endif
    func bind(_ cell: Row, _ index: Int) {
        let i: Int
        if let preparing {
            guard let current = preparing.currentIndex(of: index) else {
                // The disappearing item has already left the Rust data set.
                // Never attach its neighbour's actions to the outgoing cell.
                if openRow == nil { cell.showText("") }
                else { cell.binding?.release() }
                return
            }
            i = current
        } else {
            i = index
        }
        guard let openRow else {
            cell.showText(text(i))
            return
        }
        #if os(macOS)
        if !suspended.isEmpty, let cached = suspended.removeValue(forKey: rnkit_list_key(positions.token,Int32(i))) {
            cell.binding?.release()
            cell.view = cached.0
            cell.binding = cached.1
            return
        }
        #endif
        let binding = cell.binding ?? RowBinding()
        cell.binding = binding
        binding.release()
        #if os(macOS)
        let root = cell.view
        #else
        let root = cell.contentView
        #endif
        root.clipsToBounds = true
        binding.token = positions.token
        binding.slot = openRow(positions.token, Int32(i), Unmanaged.passUnretained(root).toOpaque())
    }
    func text(_ i:Int)->String {
        guard let ptr = rnkit_list_text(positions.token, Int32(i)) else {return ""}
        defer { rnkit_list_free(ptr) }
        return String(cString:ptr)
    }
    #if os(macOS)
    func collectionView(_ c:NSCollectionView,numberOfItemsInSection section:Int)->Int { positions.count }
    func collectionView(_ c:NSCollectionView,itemForRepresentedObjectAt path:IndexPath)->NSCollectionViewItem {
        let cell=c.makeItem(withIdentifier:cellID,for:path) as! Row
        bind(cell,path.item)
        return cell
    }
    #else
    func collectionView(_ c:UICollectionView,numberOfItemsInSection section:Int)->Int { positions.count }
    func collectionView(_ c:UICollectionView,cellForItemAt path:IndexPath)->UICollectionViewCell {
        let cell=c.dequeueReusableCell(withReuseIdentifier:cellID,for:path) as! Row
        bind(cell,path.item)
        return cell
    }
    #endif
    private var displayingRows: Bool {
        #if os(macOS)
        return !rows.indexPathsForVisibleItems().isEmpty
        #else
        return !rows.indexPathsForVisibleItems.isEmpty
        #endif
    }

    private func scroll(to point: CGPoint) {
        guard y != point.y else { return }
        #if os(macOS)
        scroll.contentView.scroll(to: point)
        scroll.reflectScrolledClipView(scroll.contentView)
        #else
        rows.setContentOffset(point, animated: false)
        #endif
    }

    private enum Edit {
        case insert(Range<Int>)
        case remove(Int)
        case move(Int, Int)

        // A collection can finish a pending scroll before entering its
        // batch closure. It requests cells by *old* index then, while the
        // Rust source already includes the edit. Track the same record.
        func currentIndex(of old: Int) -> Int? {
            switch self {
            case .insert(let range):
                return old < range.lowerBound ? old : old + range.count
            case .remove(let index):
                guard old != index else { return nil }
                return old < index ? old : old - 1
            case .move(let from, let to):
                if old == from { return to }
                if from < old && old <= to { return old - 1 }
                if to <= old && old < from { return old + 1 }
                return old
            }
        }
    }
    private var preparing: Edit?

    // Keep the old count until the collection begins its batch. This lets
    // the host transfer the current cells and their active controls by key.
    private func apply(_ edit: Edit, count: Int, anchor: CGPoint) -> Bool {
        guard positions.anchor == nil, preparing == nil else { return false }
        preparing = edit
        defer { preparing = nil }
        guard displayingRows else { return false }
        let update: () -> Void
        switch edit {
        case .insert(let range):
            // Avoid one temporary path per item when importing a large file.
            guard range.count <= 1024, positions.count + range.count == count else { return false }
            let paths = range.lazy.map { IndexPath(item: $0, section: 0) }
            #if os(macOS)
            update = { self.rows.insertItems(at: Set(paths)) }
            #else
            update = { self.rows.insertItems(at: Array(paths)) }
            #endif
        case .remove(let index):
            guard positions.count == count + 1 else { return false }
            update = { self.rows.deleteItems(at: [IndexPath(item: index, section: 0)]) }
        case .move(let from, let to):
            guard positions.count == count else { return false }
            update = {
                self.rows.moveItem(at: IndexPath(item: from, section: 0), to: IndexPath(item: to, section: 0))
            }
        }
        positions.anchor = anchor
        defer { positions.anchor = nil }
        #if os(macOS)
        rows.performBatchUpdates {
            preparing = nil
            positions.count = count
            update()
            rows.setFrameSize(positions.collectionViewContentSize)
            // Move the clip view before AppKit asks for the new visible range.
            scroll(to: anchor)
        }
        rows.layoutSubtreeIfNeeded()
        #else
        UIView.performWithoutAnimation {
            rows.performBatchUpdates {
                preparing = nil
                positions.count = count
                update()
            }
            rows.layoutIfNeeded()
        }
        #endif
        return true
    }

    func change(_ kind: Int32, _ index: Int32, _ offset: Int64, _ delta: Int32, _ flag: Bool) {
        let item = Int(index)
        #if os(macOS)
        if !suspended.isEmpty {
            switch kind {
            case 3 where delta == 0: suspended.removeValue(forKey: rnkit_list_key(positions.token,index))
            case 6: suspended.removeValue(forKey: UInt64(bitPattern: offset))
            case 8: suspended.removeAll()
            default: break
            }
        }
        if leavingWindow {
            // AppKit can return cells at the previous indices while the
            // collection is detached. Apply the position changes in order
            // and present one coherent model on reattachment.
            pendingOffset = rnkit_list_offset(positions.token, kind, index, offset, delta,
                                            flag ? 1 : 0, pendingOffset ?? y, bounds.height)
            return
        }
        #endif
        if kind == 3 && delta == 0 {
            let path = IndexPath(item: item, section: 0)
            #if os(macOS)
            if let cell = rows.item(at: path) as? Row { bind(cell, item) }
            #else
            if let cell = rows.cellForItem(at: path) as? Row { bind(cell, item) }
            #endif
            return
        }
        let token = positions.token
        let count = Int(rnkit_list_count(token))
        let target = rnkit_list_offset(token, kind, index, offset, delta, flag ? 1 : 0, y, bounds.height)
        let point = CGPoint(x: 0, y: target)
        let edit: Edit?
        switch kind {
        case 1: edit = .insert(0..<item)
        case 2: edit = .insert((count - item)..<count)
        case 3: edit = nil  // The height changed, keeping the same content.
        case 4:
            scroll(to: point)
            return
        case 5: edit = .insert(item..<(item + Int(delta)))
        case 6: edit = .remove(item)
        case 7: edit = .move(item, Int(delta))
        default: edit = nil
        }
        if let edit, apply(edit, count: count, anchor: point) { return }
        reload(at: point, resizeOnly: kind == 3)
    }

    private func reload(at point: CGPoint, resizeOnly: Bool = false) {
        if !resizeOnly {
            positions.count = Int(rnkit_list_count(positions.token))
            rows.reloadData()
        }
        positions.invalidateLayout()
        #if os(macOS)
        rows.setFrameSize(positions.collectionViewContentSize)
        rows.layoutSubtreeIfNeeded()
        #else
        rows.layoutIfNeeded()
        #endif
        scroll(to: point)
    }
}

#if os(macOS)
extension ListHost: NSCollectionViewDelegate {
    // AppKit can hold detached items in its reuse cache. End their Rust
    // subscriptions immediately, including after a long jump to the tail.
    func collectionView(_ collectionView: NSCollectionView, didEndDisplaying item: NSCollectionViewItem,
                        forRepresentedObjectAt indexPath: IndexPath) {
        guard let cell = item as? Row, let binding = cell.binding else { return }
        if leavingWindow, binding.slot != 0, indexPath.item < positions.count {
            let key = rnkit_list_key(positions.token, Int32(indexPath.item))
            suspended[key] = (cell.view, binding)
            cell.binding = nil
            cell.view = NSView()
        } else {
            binding.release()
        }
    }
    func collectionView(_ collectionView: NSCollectionView, willDisplay item: NSCollectionViewItem,
                        forRepresentedObjectAt indexPath: IndexPath) {
        if openRow != nil, let cell = item as? Row, (cell.binding?.slot ?? 0) == 0 {
            bind(cell, indexPath.item)
        }
    }
}

extension ListHost: AccessibleContainer {
    var accessibleControl: NSView { scroll }
}
#else
extension ListHost: AccessibleContainer {
    var accessibleControl: UIView { rows }
}

extension ListHost: UICollectionViewDelegate {
    func collectionView(_ collectionView: UICollectionView, didEndDisplaying cell: UICollectionViewCell,
                        forItemAt indexPath: IndexPath) {
        (cell as? Row)?.binding?.release()
    }
    func collectionView(_ collectionView: UICollectionView, willDisplay cell: UICollectionViewCell,
                        forItemAt indexPath: IndexPath) {
        if let row = cell as? Row, row.binding?.slot == 0 {
            bind(row, indexPath.item)
        }
    }
}
#endif

@MainActor @_cdecl("rnkit_swift_list")
public func makeList(_ token:UInt64,_ width:UInt16,_ height:UInt16,_ bind:BindRow?)->UnsafeMutableRawPointer {
    Unmanaged.passRetained(ListHost(token,width,height,bind)).toOpaque()
}
#if !os(macOS)
extension ListHost {
    /// The person can pull the list down to load it again. The control of
    /// the system shows work for as long as the app says so.
    func refreshing(_ on: Bool) {
        if rows.refreshControl == nil {
            let control = UIRefreshControl()
            control.addTarget(self, action: #selector(pulled), for: .valueChanged)
            rows.refreshControl = control
            // A list shorter than its view can be pulled too.
            rows.alwaysBounceVertical = true
        }
        guard let control = rows.refreshControl, control.isRefreshing != on else { return }
        if on { control.beginRefreshing() } else { control.endRefreshing() }
    }
    @objc private func pulled() { rnkit_list_pulled(positions.token) }
}
#endif
@MainActor @_cdecl("rnkit_swift_list_refreshing")
public func refreshList(_ ptr: UnsafeMutableRawPointer, _ on: Bool) {
    #if !os(macOS)
    Unmanaged<ListHost>.fromOpaque(ptr).takeUnretainedValue().refreshing(on)
    #endif
}
@MainActor @_cdecl("rnkit_swift_change")
public func changeList(_ ptr:UnsafeMutableRawPointer,_ kind:Int32,_ index:Int32,_ offset:Int64,_ delta:Int32,_ flag:Bool){
    Unmanaged<ListHost>.fromOpaque(ptr).takeUnretainedValue().change(kind,index,offset,delta,flag)
}
