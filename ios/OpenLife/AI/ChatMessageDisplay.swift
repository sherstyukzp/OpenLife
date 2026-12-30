import Foundation

/// User-visible chat text (hides wire-format JSON blocks unless developer mode is on).
enum ChatMessageDisplay {
    static func visibleText(_ raw: String, showWireFormat: Bool) -> String {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return trimmed }
        if showWireFormat { return raw }

        var text = stripOpenLifeFencedBlocks(from: raw).trimmingCharacters(in: .whitespacesAndNewlines)
        if text.isEmpty {
            text = trimmed
        }
        if let parsed = userFacingReply(fromJSON: text) {
            return parsed
        }
        if text.hasPrefix("{") || text.hasPrefix("[") {
            return friendlyNonJSONFallback(for: trimmed)
        }
        return text
    }

    static func stripOpenLifeFencedBlocks(from raw: String) -> String {
        var result = raw
        while let range = result.range(of: "```openlife") {
            if let end = result.range(of: "```", range: range.upperBound..<result.endIndex) {
                result.removeSubrange(range.lowerBound..<end.upperBound)
            } else {
                result.removeSubrange(range.lowerBound..<result.endIndex)
                break
            }
        }
        return result
    }

    static func userFacingReply(fromJSON text: String) -> String? {
        let candidate = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard candidate.hasPrefix("{"),
              let data = candidate.data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
        else {
            return nil
        }
        for key in ["reply", "message", "content", "text"] {
            if let value = obj[key] as? String {
                let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
                if !trimmed.isEmpty, !looksLikeWireJSON(trimmed) {
                    return trimmed
                }
            }
        }
        if obj["actions"] != nil {
            return "Зроблено."
        }
        return nil
    }

    private static func friendlyNonJSONFallback(for raw: String) -> String {
        if let parsed = userFacingReply(fromJSON: raw) {
            return parsed
        }
        if raw.contains("\"actions\"") || raw.contains("\"op\"") {
            return "Зроблено."
        }
        if raw.count > 280 {
            return "Отримано відповідь від асистента."
        }
        return raw
    }

    static func shortAssistantFallback(hasActions: Bool) -> String {
        hasActions ? "Зроблено." : "Отримано відповідь від асистента."
    }

    private static func looksLikeWireJSON(_ text: String) -> Bool {
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        return t.hasPrefix("{") && t.hasSuffix("}")
    }
}