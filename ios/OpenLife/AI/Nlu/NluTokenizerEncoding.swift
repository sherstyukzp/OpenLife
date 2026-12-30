import Foundation

#if OPENLIFE_NLU_ORT
import Tokenizers

enum NluTokenizerEncoding {
    static func encode(text: String, tokenizer: any Tokenizer) -> (ids: [Int64], mask: [Int64], offsets: [(Int, Int)]) {
        let ids = tokenizer.encode(text: text)
        let int64Ids = ids.map { Int64($0) }
        let mask = Array(repeating: Int64(1), count: ids.count)
        let offsets = characterOffsets(text: text, tokenizer: tokenizer, tokenIds: ids)
        return (int64Ids, mask, offsets)
    }

    /// Approximate HF `characterOffsets` for WordPiece / SentencePiece (matches Android DJL encoding).
    static func characterOffsets(text: String, tokenizer: any Tokenizer, tokenIds: [Int]) -> [(Int, Int)] {
        var offsets = Array(repeating: (0, 0), count: tokenIds.count)
        guard tokenIds.count >= 2 else { return offsets }
        let tokens = tokenizer.tokenize(text: text)
        guard !tokens.isEmpty else { return offsets }

        let utf16 = Array(text.utf16)
        var cursor = 0
        var tokenIndex = 1
        for token in tokens {
            guard tokenIndex < tokenIds.count - 1 else { break }
            var piece = token
            if piece.hasPrefix("##") {
                piece = String(piece.dropFirst(2))
            } else if piece.hasPrefix("▁") {
                piece = String(piece.dropFirst())
            }
            guard !piece.isEmpty else { continue }
            let needle = Array(piece.utf16)
            if let start = findSubsequence(haystack: utf16, needle: needle, from: cursor) {
                let end = start + needle.count
                offsets[tokenIndex] = (start, end)
                cursor = end
            }
            tokenIndex += 1
        }
        return offsets
    }

    private static func findSubsequence(haystack: [UInt16], needle: [UInt16], from: Int) -> Int? {
        guard !needle.isEmpty, from < haystack.count else { return nil }
        let limit = haystack.count - needle.count
        if limit < from { return nil }
        for i in from...limit {
            var matched = true
            for j in 0..<needle.count where haystack[i + j] != needle[j] {
                matched = false
                break
            }
            if matched { return i }
        }
        return nil
    }
}
#endif