// The host's pixel work, after the Rust probe's layer.rs: a bitmap as
// premultiplied colour and alpha, the layer solved from two captures over
// known backdrops, and the ink in a rectangle of it.

import AppKit

struct Failure: Error, CustomStringConvertible {
    let description: String
    init(_ description: String) { self.description = description }
}

/// A premultiplied colour and its alpha, each in 0...1.
struct Pixel {
    var r: Double
    var g: Double
    var b: Double
    var a: Double

    static let clear = Pixel(r: 0, g: 0, b: 0, a: 0)

    /// `#rrggbbaa` with straight alpha.
    var hex: String {
        func byte(_ value: Double) -> Int { Int((min(max(value, 0), 1) * 255).rounded()) }
        func straight(_ value: Double) -> Int { a > 0 ? byte(value / a) : 0 }
        return String(format: "#%02x%02x%02x%02x", straight(r), straight(g), straight(b), byte(a))
    }

    /// The largest difference of a channel or of the alpha.
    func distance(_ other: Pixel) -> Double {
        max(max(abs(r - other.r), abs(g - other.g)), max(abs(b - other.b), abs(a - other.a)))
    }

    fileprivate var key: UInt32 {
        func byte(_ value: Double) -> UInt32 { UInt32((min(max(value, 0), 1) * 255).rounded()) }
        let colour: UInt32 = (byte(r) << 24) | (byte(g) << 16)
        let rest: UInt32 = (byte(b) << 8) | byte(a)
        return colour | rest
    }
}

/// Pixels `x0..<x1` by `y0..<y1`, from the top left.
struct Box {
    var x0: Int
    var y0: Int
    var x1: Int
    var y1: Int

    var width: Int { max(0, x1 - x0) }
    var height: Int { max(0, y1 - y0) }
    var isEmpty: Bool { width == 0 || height == 0 }
}

struct Layer {
    let width: Int
    let height: Int
    /// Pixels a point.
    let scale: Double
    let pixels: [Pixel]

    func at(_ x: Int, _ y: Int) -> Pixel {
        guard x >= 0, y >= 0, x < width, y < height else { return .clear }
        return pixels[y * width + x]
    }

    init(width: Int, height: Int, scale: Double, pixels: [Pixel]) {
        self.width = width
        self.height = height
        self.scale = scale
        self.pixels = pixels
    }

    /// The bitmap's own bytes, no colour space converted.
    init(rep: NSBitmapImageRep, scale: Double) throws {
        guard let data = rep.bitmapData else { throw Failure("bitmapData is nil") }
        let samples = rep.samplesPerPixel
        let step = rep.bitsPerPixel / 8
        let row = rep.bytesPerRow
        guard rep.bitsPerSample == 8, !rep.isPlanar, samples == 3 || samples == 4, step >= samples else {
            throw Failure("a bitmap of \(rep.bitsPerSample) bits a sample, \(samples) samples, \(rep.bitsPerPixel) bits a pixel")
        }
        let alphaFirst = samples == 4 && rep.bitmapFormat.contains(.alphaFirst)
        let straight = samples == 4 && rep.bitmapFormat.contains(.alphaNonpremultiplied)
        let (wide, high) = (rep.pixelsWide, rep.pixelsHigh)
        func byte(_ index: Int) -> Double { Double(data[index]) }
        var pixels: [Pixel] = []
        pixels.reserveCapacity(wide * high)
        for y in 0..<high {
            for x in 0..<wide {
                let start = y * row + x * step
                let colour = alphaFirst ? start + 1 : start
                let alpha = samples == 3 ? 1.0 : byte(alphaFirst ? start : start + 3) / 255
                let factor = straight ? alpha / 255 : 1.0 / 255
                pixels.append(
                    Pixel(
                        r: byte(colour) * factor, g: byte(colour + 1) * factor, b: byte(colour + 2) * factor,
                        a: alpha))
            }
        }
        self.init(width: wide, height: high, scale: scale, pixels: pixels)
    }

    /// The pixels of a bitmap context of 8 bits, premultiplied, alpha last.
    init(context: CGContext, scale: Double) throws {
        guard let raw = context.data else { throw Failure("the bitmap context has no data") }
        let row = context.bytesPerRow
        let data = raw.bindMemory(to: UInt8.self, capacity: row * context.height)
        func share(_ index: Int) -> Double { Double(data[index]) / 255 }
        var pixels: [Pixel] = []
        pixels.reserveCapacity(context.width * context.height)
        for y in 0..<context.height {
            for x in 0..<context.width {
                let start = y * row + x * 4
                pixels.append(Pixel(r: share(start), g: share(start + 1), b: share(start + 2), a: share(start + 3)))
            }
        }
        self.init(width: context.width, height: context.height, scale: scale, pixels: pixels)
    }

    func cropped(_ box: Box) -> Layer {
        var kept: [Pixel] = []
        kept.reserveCapacity(box.width * box.height)
        for y in box.y0..<max(box.y0, box.y1) {
            for x in box.x0..<max(box.x0, box.x1) { kept.append(at(x, y)) }
        }
        return Layer(width: box.width, height: box.height, scale: scale, pixels: kept)
    }

    /// The layer over two opaque backdrops, each capture's pixel at `ground`
    /// its backdrop's: `a = 1 - (white - black) / (ground white - ground
    /// black)`, the channels' mean; with the largest difference between two
    /// channels' alphas, in bytes (a glass that answers what lies under it
    /// gives a large one).
    static func solve(black: Layer, white: Layer, ground: (x: Int, y: Int)) throws -> (layer: Layer, spread: Double) {
        guard black.width == white.width, black.height == white.height else {
            throw Failure("the captures differ in size")
        }
        let (gb, gw) = (black.at(ground.x, ground.y), white.at(ground.x, ground.y))
        let (sr, sg, sb) = (gw.r - gb.r, gw.g - gb.g, gw.b - gb.b)
        guard min(sr, min(sg, sb)) > 1.0 / 255 else {
            throw Failure("the backdrops \(gb.hex) and \(gw.hex) do not differ in every channel")
        }
        var spread = 0.0
        var solved: [Pixel] = []
        solved.reserveCapacity(black.pixels.count)
        for (b, w) in zip(black.pixels, white.pixels) {
            let ar = 1 - (w.r - b.r) / sr
            let ag = 1 - (w.g - b.g) / sg
            let ab = 1 - (w.b - b.b) / sb
            spread = max(spread, (max(ar, max(ag, ab)) - min(ar, min(ag, ab))) * 255)
            let a = min(max((ar + ag + ab) / 3, 0), 1)
            func channel(_ value: Double, _ backdrop: Double) -> Double { min(max(value - (1 - a) * backdrop, 0), a) }
            solved.append(Pixel(r: channel(b.r, gb.r), g: channel(b.g, gb.g), b: channel(b.b, gb.b), a: a))
        }
        return (Layer(width: black.width, height: black.height, scale: black.scale, pixels: solved), spread)
    }

    /// The pixels `rect` (points from the top left) covers, to the nearest
    /// pixel, within the layer.
    func box(_ rect: CGRect) -> Box {
        func pixel(_ value: CGFloat, _ limit: Int) -> Int {
            Int(min(max((Double(value) * scale).rounded(), 0), Double(limit)))
        }
        return Box(
            x0: pixel(rect.minX, width), y0: pixel(rect.minY, height), x1: pixel(rect.maxX, width),
            y1: pixel(rect.maxY, height))
    }

    /// The commonest pixel in `box`, and how many it is.
    func commonest(_ box: Box) -> (pixel: Pixel, count: Int) {
        var counts: [UInt32: (pixel: Pixel, count: Int)] = [:]
        for y in box.y0..<max(box.y0, box.y1) {
            for x in box.x0..<max(box.x0, box.x1) {
                let pixel = at(x, y)
                counts[pixel.key, default: (pixel, 0)].count += 1
            }
        }
        return counts.values.max(by: { $0.count < $1.count }) ?? (Pixel.clear, 0)
    }

    /// What in `box` differs from `ground`: every pixel more than an eighth
    /// of the largest difference from it (and more than 5 bytes); nil where
    /// nothing differs so much.
    func ink(_ box: Box, over ground: Pixel) -> Ink? {
        guard !box.isEmpty else { return nil }
        var farthest = 0.0
        var strongest = ground
        for y in box.y0..<box.y1 {
            for x in box.x0..<box.x1 {
                let distance = at(x, y).distance(ground)
                if distance > farthest {
                    farthest = distance
                    strongest = at(x, y)
                }
            }
        }
        guard farthest > 5.0 / 255 else { return nil }
        let least = max(farthest / 8, 5.0 / 255)
        var columns = [Double](repeating: 0, count: box.width)
        var rows = [Double](repeating: 0, count: box.height)
        var area = 0.0
        var count = 0
        for y in box.y0..<box.y1 {
            for x in box.x0..<box.x1 {
                let distance = at(x, y).distance(ground)
                guard distance > least else { continue }
                let share = distance / farthest
                columns[x - box.x0] = max(columns[x - box.x0], share)
                rows[y - box.y0] = max(rows[y - box.y0], share)
                area += share
                count += 1
            }
        }
        guard let left = columns.firstIndex(where: { $0 > 0 }), let right = columns.lastIndex(where: { $0 > 0 }),
            let top = rows.firstIndex(where: { $0 > 0 }), let bottom = rows.lastIndex(where: { $0 > 0 })
        else { return nil }
        let found = Box(x0: box.x0 + left, y0: box.y0 + top, x1: box.x0 + right + 1, y1: box.y0 + bottom + 1)
        return Ink(
            box: found, pixels: count, strongest: strongest, commonest: commonest(found).pixel, area: area,
            columns: Array(columns[left...right]), rows: Array(rows[top...bottom]), scale: scale)
    }

    /// The ink of `box` in groups from left to right, two inks with at least
    /// `gap` points of empty columns between them being two groups.
    func groups(_ box: Box, over ground: Pixel, gap: Double) -> [Ink] {
        guard let whole = ink(box, over: ground) else { return [] }
        return whole.columnRuns(gap: gap).compactMap { run in
            ink(Box(x0: run.start, y0: box.y0, x1: run.end, y1: box.y1), over: ground)
        }
    }
}

struct Ink {
    let box: Box
    let pixels: Int
    /// The pixel farthest from the ground.
    let strongest: Pixel
    let commonest: Pixel
    /// The pixels' shares of the strongest one's distance, summed.
    let area: Double
    /// Per column and row of `box` the largest share.
    let columns: [Double]
    let rows: [Double]
    let scale: Double

    func columnRuns(gap: Double) -> [(start: Int, end: Int)] { runs(columns, from: box.x0, gap: gap) }
    func rowRuns(gap: Double) -> [(start: Int, end: Int)] { runs(rows, from: box.y0, gap: gap) }

    private func runs(_ shares: [Double], from origin: Int, gap: Double) -> [(start: Int, end: Int)] {
        var found: [(start: Int, end: Int)] = []
        for (index, share) in shares.enumerated() where share > 0 {
            let at = origin + index
            if let last = found.last, Double(at - last.end) < max(gap * scale, 1) {
                found[found.count - 1].end = at + 1
            } else {
                found.append((at, at + 1))
            }
        }
        return found
    }

    /// The ink's sides in points, a side's outermost column or row counted by
    /// its largest share: exact for a straight upright or level edge.
    var left: Double { (Double(box.x0) + 1 - (columns.first ?? 1)) / scale }
    var right: Double { (Double(box.x1) - 1 + (columns.last ?? 1)) / scale }
    var top: Double { (Double(box.y0) + 1 - (rows.first ?? 1)) / scale }
    var bottom: Double { (Double(box.y1) - 1 + (rows.last ?? 1)) / scale }
    var areaPoints: Double { area / (scale * scale) }

    /// The ink's whole pixels in points from `origin`.
    func boxValue(from origin: CGPoint) -> Value {
        let x = Double(box.x0) / scale
        let y = Double(box.y0) / scale
        let wide = Double(box.width) / scale
        let high = Double(box.height) / scale
        return nums([x - Double(origin.x), y - Double(origin.y), wide, high])
    }

    /// The ink in points from `origin`.
    func table(from origin: CGPoint) -> Table {
        let t = Table()
        let (x, y) = (Double(origin.x), Double(origin.y))
        t["box_pt_xywh"] = boxValue(from: origin)
        t["sides_pt_ltrb"] = nums([left - x, top - y, right - x, bottom - y])
        t["strongest"] = .text(strongest.hex)
        t["commonest"] = .text(commonest.hex)
        t["area_pt2"] = .number(areaPoints)
        t["pixels"] = .integer(pixels)
        return t
    }

    /// The stroke of a chevron of two equal legs by its area: the stroke `t`
    /// at which two legs from side to side of the ink's sides, `t` wide with
    /// round ends, cover `areaPoints`.
    var chevronStroke: Double? {
        let (w, h) = (right - left, bottom - top)
        let (along, across) = w >= h ? (w, h) : (h, w)
        var t = 0.05
        while t < across {
            let leg = (pow((along - t) / 2, 2) + pow(across - t, 2)).squareRoot()
            if 2 * leg * t + Double.pi * t * t / 4 >= areaPoints { return t }
            t += 0.01
        }
        return nil
    }
}
