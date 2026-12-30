import Foundation

struct NluResult: Equatable, Sendable {
    var intent: String
    var confidence: Float
    var slots: [String: String]
}

enum NluDecoder {
    static func softmaxArgmax(_ logits: [Float]) -> (Int, Float) {
        guard !logits.isEmpty else { return (0, 0) }
        let max = logits.max() ?? 0
        let exps = logits.map { exp($0 - max) }
        let sum = exps.reduce(0, +)
        var best = 0
        var bestP: Float = 0
        for (i, e) in exps.enumerated() {
            let p = Float(e / sum)
            if p > bestP {
                bestP = p
                best = i
            }
        }
        return (best, bestP)
    }

    static func slotsFromTags(text: String, offsets: [(Int, Int)], tags: [String]) -> [String: String] {
        var slots: [String: String] = [:]
        var cur: String?
        var start = 0
        var end = 0

        func flush(_ slot: String) {
            let utf16 = text.utf16
            let safeEnd = min(end, utf16.count)
            guard start < safeEnd, start < utf16.count else { return }
            let a = utf16.index(utf16.startIndex, offsetBy: start)
            let b = utf16.index(utf16.startIndex, offsetBy: safeEnd)
            let value = String(utf16[a..<b]).trimmingCharacters(in: .whitespacesAndNewlines)
            guard !value.isEmpty else { return }
            slots[slot] = value
        }

        for i in 0..<min(offsets.count, tags.count) {
            let (a, b) = offsets[i]
            if a == b { continue }
            let tag = tags[i]
            let slotName: String?
            if tag == "O" {
                slotName = nil
            } else if tag.hasPrefix("B-") {
                slotName = String(tag.dropFirst(2))
            } else if tag.hasPrefix("I-") {
                slotName = String(tag.dropFirst(2))
            } else {
                slotName = nil
            }
            let continues = slotName != nil && cur == slotName && !tag.hasPrefix("B-")
            if continues {
                end = b
                continue
            }
            if let prev = cur { flush(prev) }
            cur = slotName
            start = a
            end = b
        }
        if let prev = cur { flush(prev) }
        return slots
    }
}