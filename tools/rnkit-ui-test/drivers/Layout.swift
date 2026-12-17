import CoreGraphics

// AX and XCTest both report screen coordinates in points, positive y downward.
private struct Measure: Decodable {
    let from, to: Int
    let expected, tolerance: Double

    func distance(_ target: CGRect, _ anchor: CGRect) -> Double? {
        guard !target.isNull, !target.isInfinite, !anchor.isNull, !anchor.isInfinite else { return nil }
        func edge(_ frame: CGRect, _ index: Int) -> CGFloat {
            [frame.minX, frame.minY, frame.maxX, frame.maxY][index]
        }
        let delta = Double(edge(target, to) - edge(anchor, from))
        return delta.isFinite ? delta : nil
    }

    func accepts(_ distance: Double) -> Bool {
        abs(distance - expected) <= tolerance
    }
}
