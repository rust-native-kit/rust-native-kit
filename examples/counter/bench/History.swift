import Foundation
import QuartzCore
#if os(macOS)
import AppKit
#else
import UIKit
#endif

private let firstID = 1_000_000
private let pageSize = 100
private let rowHeight: CGFloat = 48

// A direct, fixed-height implementation for this workload. It only computes
// attributes in the visible range, as does the Kit's collection view.
private final class HistoryLayout: Layout {
    var count = 100_000
    var anchor: CGPoint?
    override func targetContentOffset(forProposedContentOffset proposed: CGPoint) -> CGPoint {
        anchor ?? proposed
    }
    override var collectionViewContentSize: CGSize {
        CGSize(width: 300, height: CGFloat(count) * rowHeight)
    }
    override func layoutAttributesForItem(at path: IndexPath) -> Attributes? {
        guard path.item < count else { return nil }
        #if os(macOS)
        let a = Attributes(forItemWith: path)
        #else
        let a = Attributes(forCellWith: path)
        #endif
        a.frame = CGRect(x: 0, y: CGFloat(path.item) * rowHeight, width: 300, height: rowHeight)
        return a
    }
    func visible(_ rect: CGRect) -> [Attributes] {
        let start = max(0, Int(rect.minY / rowHeight))
        let end = min(count, Int(ceil(rect.maxY / rowHeight)))
        if start >= end { return [] }
        return (start..<end).compactMap { layoutAttributesForItem(at: IndexPath(item: $0, section: 0)) }
    }
    #if os(macOS)
    override func layoutAttributesForElements(in rect: CGRect) -> [Attributes] { visible(rect) }
    #else
    override func layoutAttributesForElements(in rect: CGRect) -> [Attributes]? { visible(rect) }
    #endif
}

#if os(macOS)
private final class MessageRow: NSCollectionViewItem {
    override func loadView() {
        view = View()
        let title = Label(labelWithString: "")
        title.maximumNumberOfLines = 1
        title.lineBreakMode = .byTruncatingTail
        view.addSubview(title)
        textField = title
    }
    override func viewDidLayout() {
        super.viewDidLayout()
        textField?.frame = CGRect(x: 0, y: (view.bounds.height - 22) / 2, width: view.bounds.width, height: 22)
    }
}
#else
private final class MessageRow: UICollectionViewCell {
    lazy var title: UILabel = {
        let v = UILabel(frame: contentView.bounds)
        v.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        v.font = .preferredFont(forTextStyle: .body)
        v.adjustsFontForContentSizeCategory = true
        contentView.addSubview(v)
        return v
    }()
}
#endif

@MainActor private func offset(_ rows: Collection) -> CGFloat {
    #if os(macOS)
    return rows.enclosingScrollView!.contentView.bounds.minY
    #else
    return rows.contentOffset.y
    #endif
}

@MainActor private func scrollTo(_ rows: Collection, _ point: CGPoint) {
    #if os(macOS)
    let scroll = rows.enclosingScrollView!
    scroll.contentView.scroll(to: point)
    scroll.reflectScrolledClipView(scroll.contentView)
    #else
    rows.setContentOffset(point, animated: false)
    #endif
}

@MainActor final class HistoryFeed: NSObject, Source {
    private let layout = HistoryLayout()
    // Oldest at the end so that adding a page does not copy the whole history.
    private var ids = Array((firstID..<(firstID + 100_000)).reversed())
    #if os(macOS)
    private let rows = Collection()
    private let scroll = NSScrollView()
    #else
    private lazy var rows = Collection(frame: CGRect(x: 0, y: 0, width: 300, height: 192),
                                       collectionViewLayout: layout)
    #endif
    func mount(_ root: View) {
        let older = button("Older")
        #if os(macOS)
        rows.frame = CGRect(origin: .zero, size: layout.collectionViewContentSize)
        rows.collectionViewLayout = layout
        rows.register(MessageRow.self, forItemWithIdentifier: cellID)
        rows.backgroundColors = [.clear]
        scroll.hasVerticalScroller = true
        scroll.drawsBackground = false
        scroll.documentView = rows
        let viewport = scroll
        let draft = NSTextField()
        draft.placeholderString = "메시지"
        older.target = self
        older.action = #selector(loadPage)
        #else
        rows.backgroundColor = .clear
        rows.contentInsetAdjustmentBehavior = .never
        rows.register(MessageRow.self, forCellWithReuseIdentifier: cellID)
        let viewport = rows
        let draft = UITextField()
        draft.placeholder = "메시지"
        older.addTarget(self, action: #selector(loadPage), for: .touchUpInside)
        #endif
        rows.dataSource = self
        viewport.widthAnchor.constraint(equalToConstant: 300).isActive = true
        viewport.heightAnchor.constraint(equalToConstant: 192).isActive = true
        draft.widthAnchor.constraint(equalToConstant: 300).isActive = true
        draft.heightAnchor.constraint(equalToConstant: 48).isActive = true
        let actions = stack([older] + ["Grow", "Edit", "New", "End"].map(button), horizontal: true, gap: 4)
        center(stack([viewport, actions, draft, label("")], horizontal: false, gap: 8), in: root)
    }
    @objc private func loadPage() {
        let target = CGPoint(x: 0, y: offset(rows) + rowHeight * CGFloat(pageSize))
        let paths = (0..<pageSize).map { IndexPath(item: $0, section: 0) }
        layout.anchor = target
        defer { layout.anchor = nil }
        func extend() {
            for _ in 0..<pageSize { ids.append(ids.last! - 1) }
            layout.count = ids.count
        }
        #if os(macOS)
        rows.performBatchUpdates {
            extend()
            rows.insertItems(at: Set(paths))
            rows.setFrameSize(self.layout.collectionViewContentSize)
            scrollTo(self.rows, target)
        }
        rows.layoutSubtreeIfNeeded()
        #else
        UIView.performWithoutAnimation {
            rows.performBatchUpdates {
                extend()
                rows.insertItems(at: paths)
            }
            rows.layoutIfNeeded()
        }
        #endif
    }
    func collectionView(_ c: Collection, numberOfItemsInSection section: Int) -> Int { ids.count }
    private func line(_ path: IndexPath) -> String {
        "\(ids[ids.count - 1 - path.item]) · 메시지"
    }
    #if os(macOS)
    func collectionView(_ c: Collection, itemForRepresentedObjectAt path: IndexPath) -> NSCollectionViewItem {
        let row = c.makeItem(withIdentifier: cellID, for: path) as! MessageRow
        _ = row.view
        row.textField!.stringValue = line(path)
        return row
    }
    #else
    func collectionView(_ c: Collection, cellForItemAt path: IndexPath) -> UICollectionViewCell {
        let row = c.dequeueReusableCell(withReuseIdentifier: cellID, for: path) as! MessageRow
        row.title.text = line(path)
        return row
    }
    #endif
}

// Only the list is moved. A page response is delivered synchronously from
// the same display callback every eight moves. Capture the offset against
// the actual cell text and frame, both now and at the start of the next tick.
@MainActor final class HistoryTrial: NSObject {
    static let shared = HistoryTrial()
    private let trial = Trial.shared
    private var rows: Collection { trial.rows }
    private let warm = 32
    private let sweep = 96
    private let every = 8
    private var step = 0
    private var first = firstID
    private var expected = 50_000 * rowHeight + 19
    private var older: Button!
    private var startCPU = 0.0
    private var bindings = 0
    private var mismatch = [[String: Any]]()
    private var errors = [CGFloat]()
    private var settled = [CGFloat]()
    private var stamps = [UInt64]()
    private var updates = [UInt64]()
    private var ready = [UInt64]()

    func start() {
        let root = trial.mount(historyTrial: true)
        older = root.find(Button.self)!
        #if os(macOS)
        precondition(older.title == "Older")
        let viewport = rows.enclosingScrollView!
        let link = root.displayLink(target: self, selector: #selector(tick))
        #else
        precondition(older.currentTitle == "Older")
        let viewport = rows
        let link = CADisplayLink(target: self, selector: #selector(tick))
        #endif
        trial.record["width"] = viewport.bounds.width
        trial.record["height"] = viewport.bounds.height
        precondition(viewport.bounds.size == CGSize(width: 300, height: 192), "\(viewport.bounds)")
        scrollTo(rows, CGPoint(x: 0, y: expected))
        trial.link = link
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) {
            link.preferredFrameRateRange = CAFrameRateRange(minimum: 60, maximum: 60, preferred: 60)
            link.add(to: .main, forMode: .common)
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 24) { fatalError("History timeout") }
    }

    private func position(_ phase: String) -> CGFloat {
        let y = offset(rows)
        let path = IndexPath(item: Int(y / rowHeight), section: 0)
        #if os(macOS)
        let cell = rows.item(at: path)!.view
        let value = cell.find(Label.self)?.stringValue
        #else
        let cell = rows.cellForItem(at: path)!
        let value = cell.find(Label.self)?.text
        #endif
        let message = first + path.item
        if value != "\(message) · 메시지" {
            bindings += 1
            if mismatch.count < 16 {
                mismatch.append(["step": step, "phase": phase, "expected": message, "found": value ?? "missing",
                                 "item": path.item, "top": cell.frame.minY, "offset": y])
            }
        }
        precondition(cell.frame.height == rowHeight)
        return CGFloat(message - firstID) * rowHeight + y - cell.frame.minY
    }

    @objc private func tick(_ link: CADisplayLink) {
        let timestamp = UInt64((link.timestamp * 1_000_000_000).rounded())
        if step > 0 { settled.append(position("next") - expected) }
        if step == warm + sweep * 2 {
            trial.link?.invalidate()
            let measured = stamps.dropFirst(warm)
            var report = trial.record
            #if os(macOS)
            report["platform"] = "macos"
            #else
            report["platform"] = "ios"
            #endif
            report["mode"] = trial.isKit ? "rnkit" : "native"
            report["cpuMs"] = cpu() - startCPU
            report["residentKB"] = Int(resident() * 1024)
            report["elapsedNs"] = timestamp - measured.first!
            report["hz"] = 60
            report["warmup"] = warm
            report["row"] = rowHeight
            report["count"] = rows.numberOfItems(inSection: 0)
            report["page"] = pageSize
            report["every"] = every
            report["bindingErrors"] = bindings
            report["firstMismatches"] = mismatch
            let warmError: CGFloat = (errors.prefix(warm) + settled.prefix(warm)).map { abs($0) }.max()!
            report["warmMaxError"] = warmError
            report["errors"] = Array(errors.dropFirst(warm))
            report["settled"] = Array(settled.dropFirst(warm))
            report["tickNs"] = measured.map { $0 - measured.first! }
            report["readyNs"] = Array(ready.dropFirst(warm))
            report["updateNs"] = Array(updates.dropFirst(warm))
            trial.record = report
            older = nil
            trial.finish()
            return
        }
        if step == warm { startCPU = cpu() }
        stamps.append(timestamp)
        let dy = step < warm + sweep ? rowHeight / 3 : -rowHeight / 3
        expected += dy
        let start = DispatchTime.now().uptimeNanoseconds
        scrollTo(rows, CGPoint(x: 0, y: offset(rows) + dy))
        if step.isMultiple(of: every) {
            #if os(macOS)
            precondition(older.sendAction(older.action, to: older.target))
            #else
            older.sendActions(for: .touchUpInside)
            #endif
            first -= pageSize
        }
        updates.append(DispatchTime.now().uptimeNanoseconds - start)
        #if os(macOS)
        rows.layoutSubtreeIfNeeded()
        #else
        rows.layoutIfNeeded()
        #endif
        ready.append(DispatchTime.now().uptimeNanoseconds - start)
        precondition(rows.numberOfItems(inSection: 0) == 100_000 + firstID - first)
        errors.append(position("layout") - expected)
        step += 1
    }
}
