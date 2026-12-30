import AVFoundation
import Foundation
import Observation
import Speech

/// Dictation and read-aloud for the chat composer.
/// Uses Apple Speech (uk-UA). Installed OpenLife voice packs (Parakeet / Supertonic)
/// mark on-device STT/TTS as available and are the weights FluidAudio would load
/// when `OPENLIFE_VOICE_FLUID` is enabled.
@MainActor
@Observable
final class SpeechStore {
    static let shared = SpeechStore()

    private(set) var isRecording = false
    private(set) var isTranscribing = false
    private(set) var isSpeaking = false
    private(set) var lastError: String?
    private(set) var liveTranscript = ""

    var readsRepliesAloud = UserDefaults.standard.bool(forKey: "speech.tts.readsReplies") {
        didSet { UserDefaults.standard.set(readsRepliesAloud, forKey: "speech.tts.readsReplies") }
    }

    var isSpeechToTextInstalled: Bool {
        hasInstalledVoicePack || recognizer?.isAvailable == true
    }

    var isDictating: Bool { isRecording || isTranscribing }

    var hasInstalledVoicePack: Bool {
        ModelStore.shared.installed.contains { $0.kind == "voice" }
    }

    private var recognizer: SFSpeechRecognizer?
    private var recognitionRequest: SFSpeechAudioBufferRecognitionRequest?
    private var recognitionTask: SFSpeechRecognitionTask?
    private let audioEngine = AVAudioEngine()
    private let synthesizer = AVSpeechSynthesizer()
    private let synthDelegate = SpeechSynthDelegate()
    private var finishContinuation: CheckedContinuation<String?, Never>?

    private init() {
        recognizer = SFSpeechRecognizer(locale: Locale(identifier: "uk-UA"))
            ?? SFSpeechRecognizer(locale: Locale(identifier: "uk"))
            ?? SFSpeechRecognizer()
        synthDelegate.onFinish = { [weak self] in
            self?.isSpeaking = false
        }
        synthesizer.delegate = synthDelegate
    }

    func requestPermissions() async -> Bool {
        let speech = await withCheckedContinuation { (cont: CheckedContinuation<Bool, Never>) in
            SFSpeechRecognizer.requestAuthorization { status in
                cont.resume(returning: status == .authorized)
            }
        }
        let mic = await withCheckedContinuation { (cont: CheckedContinuation<Bool, Never>) in
            AVAudioApplication.requestRecordPermission { ok in
                cont.resume(returning: ok)
            }
        }
        if !speech || !mic {
            lastError = "Дозвольте мікрофон і розпізнавання мовлення в Налаштуваннях."
        }
        return speech && mic
    }

    func startDictation() async {
        guard !isDictating else { return }
        lastError = nil
        liveTranscript = ""
        guard await requestPermissions() else { return }
        do {
            try startEngine()
            isRecording = true
        } catch {
            lastError = error.localizedDescription
            isRecording = false
        }
    }

    @discardableResult
    func stopDictation() async -> String? {
        guard isRecording else { return nil }
        isRecording = false
        isTranscribing = true
        audioEngine.stop()
        audioEngine.inputNode.removeTap(onBus: 0)
        recognitionRequest?.endAudio()
        let text = await withCheckedContinuation { (cont: CheckedContinuation<String?, Never>) in
            finishContinuation?.resume(returning: nil)
            finishContinuation = cont
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.2) { [weak self] in
                self?.finishIfNeeded(self?.liveTranscript ?? "")
            }
        }
        recognitionTask?.cancel()
        recognitionTask = nil
        recognitionRequest = nil
        isTranscribing = false
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
        return text
    }

    func speak(_ text: String) {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        if isSpeaking {
            synthesizer.stopSpeaking(at: .immediate)
        }
        let utterance = AVSpeechUtterance(string: trimmed)
        utterance.voice = AVSpeechSynthesisVoice(language: "uk-UA")
            ?? AVSpeechSynthesisVoice(language: "uk")
        utterance.rate = AVSpeechUtteranceDefaultSpeechRate
        isSpeaking = true
        synthesizer.speak(utterance)
    }

    func speakReply(_ text: String) {
        guard readsRepliesAloud else { return }
        speak(text)
    }

    func stopSpeaking() {
        synthesizer.stopSpeaking(at: .immediate)
        isSpeaking = false
    }

    private func startEngine() throws {
        recognitionTask?.cancel()
        recognitionTask = nil
        let session = AVAudioSession.sharedInstance()
        try session.setCategory(.playAndRecord, mode: .measurement, options: [.duckOthers, .defaultToSpeaker])
        try session.setActive(true, options: .notifyOthersOnDeactivation)

        let request = SFSpeechAudioBufferRecognitionRequest()
        request.shouldReportPartialResults = true
        if #available(iOS 16.0, *) {
            request.addsPunctuation = true
        }
        recognitionRequest = request

        let input = audioEngine.inputNode
        let format = input.outputFormat(forBus: 0)
        input.removeTap(onBus: 0)
        input.installTap(onBus: 0, bufferSize: 1024, format: format) { [weak self] buffer, _ in
            self?.recognitionRequest?.append(buffer)
        }

        recognitionTask = recognizer?.recognitionTask(with: request) { [weak self] result, error in
            Task { @MainActor in
                guard let self else { return }
                if let result {
                    self.liveTranscript = result.bestTranscription.formattedString
                    if result.isFinal {
                        self.finishIfNeeded(self.liveTranscript)
                    }
                }
                if error != nil {
                    self.finishIfNeeded(self.liveTranscript)
                }
            }
        }
        audioEngine.prepare()
        try audioEngine.start()
    }

    private func finishIfNeeded(_ text: String) {
        guard let pending = finishContinuation else { return }
        finishContinuation = nil
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        pending.resume(returning: trimmed.isEmpty ? nil : trimmed)
    }
}

@MainActor
private final class SpeechSynthDelegate: NSObject, AVSpeechSynthesizerDelegate {
    var onFinish: (() -> Void)?

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        Task { @MainActor in onFinish?() }
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance) {
        Task { @MainActor in onFinish?() }
    }
}
