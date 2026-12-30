import Foundation

// ONNX Runtime + HuggingFace Tokenizers (SPM) — add in Xcode:
// - https://github.com/microsoft/onnxruntime-swift-package-manager (product:OnnxRuntimeBindings)
// - https://github.com/huggingface/swift-transformers (product:Tokenizers)
// When packages are linked, set OPENLIFE_NLU_ORT=1 in Swift Active Compilation Conditions.

#if OPENLIFE_NLU_ORT
import OnnxRuntimeBindings
import Tokenizers
#endif

/// Loads `command/<version>/` format-7 packs and runs `nlu.int8.onnx` when ONNX SPM is linked.
@MainActor
final class NluEngine {
    static let shared = NluEngine(modelsRoot: ModelStorePaths.modelsRoot)

    private let modelsRoot: URL
    private var loadedVersion: String?
    private(set) var isModelLoaded = false
    private(set) var lastLoadError: String?

#if OPENLIFE_NLU_ORT
    private var env: ORTEnv?
    private var session: ORTSession?
    private var tokenizer: Tokenizer?
    private var labels: CommandPackLocator.NluLabels?
#endif

    init(modelsRoot: URL) {
        self.modelsRoot = modelsRoot
    }

    /// Loads ONNX + tokenizer after model sync or when opening Settings (updates `runtimeStatus`).
    func refreshRuntime() async {
        _ = await loadIfNeeded()
    }

    func invalidate() {
        OpenLifeDiagnostics.record(.nlu, "invalidate loaded=\(loadedVersion ?? "none")")
        loadedVersion = nil
        isModelLoaded = false
        lastLoadError = nil
#if OPENLIFE_NLU_ORT
        session = nil
        tokenizer = nil
        env = nil
        labels = nil
#endif
    }

    /// Installed command-pack version shown in developer reports.
    var packVersion: String? {
        CommandPackLocator.findLatest(root: modelsRoot)?.version
    }

    /// User-facing hint for Settings → Моделі.
    var runtimeStatus: String {
#if OPENLIFE_NLU_ORT
        guard CommandPackLocator.findLatest(root: modelsRoot) != nil else {
            return "Завантажте command-пак з сервера"
        }
        if isModelLoaded, let loadedVersion {
            return "Готово (\(loadedVersion))"
        }
        if let lastLoadError { return lastLoadError }
        return "Модель ще не завантажена (очікуємо перший запуск)"
#else
        return "Збірка без ONNX (потрібен OPENLIFE_NLU_ORT)"
#endif
    }

    func predict(_ text: String) async -> NluResult? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, await loadIfNeeded() else { return nil }
#if OPENLIFE_NLU_ORT
        return predictOrt(trimmed)
#else
        return nil
#endif
    }

#if OPENLIFE_NLU_ORT
    private func predictOrt(_ text: String) -> NluResult? {
        guard let session, let tokenizer, let labels else { return nil }
        do {
            let encoded = NluTokenizerEncoding.encode(text: text, tokenizer: tokenizer)
            let seq = encoded.ids.count
            let shape: [NSNumber] = [1, NSNumber(value: seq)]
            let idsData = NSMutableData(
                bytes: encoded.ids,
                length: encoded.ids.count * MemoryLayout<Int64>.size
            )
            let maskData = NSMutableData(
                bytes: encoded.mask,
                length: encoded.mask.count * MemoryLayout<Int64>.size
            )
            let idsTensor = try ORTValue(tensorData: idsData, elementType: .int64, shape: shape)
            let maskTensor = try ORTValue(tensorData: maskData, elementType: .int64, shape: shape)
            let outputs = try session.run(
                withInputs: ["input_ids": idsTensor, "attention_mask": maskTensor],
                outputNames: Set(["intent_logits", "slot_logits"]),
                runOptions: nil
            )
            guard let intentTensor = outputs["intent_logits"],
                  let slotTensor = outputs["slot_logits"] else { return nil }
            let intentLogits = try tensorFloatVector(intentTensor)
            let (intentIdx, confidence) = NluDecoder.softmaxArgmax(intentLogits)
            let intent = labels.intents.indices.contains(intentIdx)
                ? labels.intents[intentIdx]
                : "intent_\(intentIdx)"
            let nTags = labels.tags.count
            let slotRows = try tensorSlotMatrix(slotTensor, tagCount: nTags)
            let offsets = encoded.offsets
            var tagStrings: [String] = []
            for row in slotRows {
                var best = 0
                var bestVal = -Float.infinity
                for c in 0..<min(nTags, row.count) where row[c] > bestVal {
                    bestVal = row[c]
                    best = c
                }
                tagStrings.append(labels.tags.indices.contains(best) ? labels.tags[best] : "O")
            }
            let slots = NluDecoder.slotsFromTags(text: text, offsets: offsets, tags: tagStrings)
            return NluResult(intent: intent, confidence: confidence, slots: slots)
        } catch {
            return nil
        }
    }

    private func tensorFloatVector(_ value: ORTValue) throws -> [Float] {
        let info = try value.tensorTypeAndShapeInfo()
        let count = info.shape.reduce(1) { $0 * ($1 as? Int ?? 1) }
        let raw = try value.tensorData() as Data
        return raw.withUnsafeBytes { buffer in
            Array(buffer.bindMemory(to: Float.self).prefix(count))
        }
    }

    private func tensorSlotMatrix(_ value: ORTValue, tagCount: Int) throws -> [[Float]] {
        let info = try value.tensorTypeAndShapeInfo()
        guard info.shape.count >= 3 else { return [] }
        let seq = info.shape[1] as? Int ?? 0
        let width = info.shape[2] as? Int ?? tagCount
        let raw = try value.tensorData() as Data
        let flat = raw.withUnsafeBytes { Array($0.bindMemory(to: Float.self)) }
        var rows: [[Float]] = []
        for t in 0..<seq {
            let start = t * width
            rows.append(Array(flat[start..<min(start + width, flat.count)]))
        }
        return rows
    }
#endif

    @discardableResult
    private func loadIfNeeded() async -> Bool {
        let audit = CommandPackLocator.auditCommandPacks(root: modelsRoot)
        guard let pack = audit.selected else {
            loadedVersion = nil
            isModelLoaded = false
            lastLoadError = "Немає встановленого command-паку"
            let summary = CommandPackLocator.auditSummary(audit) ?? "no command packs"
            OpenLifeDiagnostics.record(.nlu, "load skipped: \(summary)")
            return false
        }
        if pack.version == loadedVersion, isModelLoaded {
#if OPENLIFE_NLU_ORT
            return session != nil && tokenizer != nil
#else
            return false
#endif
        }
        invalidate()
        OpenLifeDiagnostics.record(
            .nlu,
            "load attempt version=\(pack.version) dir=\(pack.directory.path)"
        )
#if OPENLIFE_NLU_ORT
        do {
            env = try ORTEnv(loggingLevel: .warning)
            guard let env else {
                lastLoadError = "ORTEnv недоступний"
                return false
            }
            let modelURL = pack.directory
                .appendingPathComponent(CommandPackLocator.modelFile)
                .standardizedFileURL
            guard FileManager.default.isReadableFile(atPath: modelURL.path) else {
                lastLoadError = "Немає доступу до \(CommandPackLocator.modelFile)"
                return false
            }
            session = try ORTSession(env: env, modelPath: modelURL.path, sessionOptions: nil)
            tokenizer = try await AutoTokenizer.from(modelFolder: pack.directory.standardizedFileURL)
            labels = pack.labels
            loadedVersion = pack.version
            isModelLoaded = true
            lastLoadError = nil
            OpenLifeDiagnostics.record(.nlu, "ORT load ok version=\(pack.version)")
            return true
        } catch {
            lastLoadError = error.localizedDescription
            isModelLoaded = false
            loadedVersion = nil
            OpenLifeDiagnostics.record(.nlu, "ORT load failed: \(error.localizedDescription)")
            return false
        }
#else
        lastLoadError = "Збірка без ONNX (додайте SPM і OPENLIFE_NLU_ORT)"
        OpenLifeDiagnostics.record(.nlu, "load failed: build without OPENLIFE_NLU_ORT")
        return false
#endif
    }
}