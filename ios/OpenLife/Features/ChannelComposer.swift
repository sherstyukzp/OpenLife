import SwiftUI

/// TacticMap `AssistantComposer` adapted for OpenLife chat: mic, waveform, send.
struct ChannelComposer: View {
    @Binding var draft: String
    var sending: Bool
    var onSend: () -> Void
    var onDictated: () -> Void = {}

    @Bindable private var speech = SpeechStore.shared
    @State private var showsMicPrompt = false

    var body: some View {
        field
            .padding(4)
            .background(.ultraThinMaterial, in: RoundedRectangle(cornerRadius: 26, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 26, style: .continuous)
                    .strokeBorder(Color.primary.opacity(0.08))
            )
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(Color(.systemGroupedBackground))
            .alert("Потрібен доступ", isPresented: $showsMicPrompt) {
                Button("OK", role: .cancel) {}
            } message: {
                Text("Дозвольте мікрофон і розпізнавання мовлення, щоб диктувати українською.")
            }
    }

    private var canSend: Bool {
        !sending && !draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    private var field: some View {
        HStack(alignment: .bottom, spacing: 6) {
            if speech.isRecording {
                DictationWaveform()
            } else {
                TextField("Повідомлення", text: $draft, axis: .vertical)
                    .lineLimit(1 ... 6)
                    .textFieldStyle(.plain)
                    .padding(.leading, 16)
                    .padding(.vertical, 10)
                    .disabled(sending)
                    .accessibilityIdentifier("channelDraft")
                    .accessibilityLabel("Повідомлення")
            }

            if sending {
                ProgressView()
                    .frame(width: 36, height: 36)
            } else if speech.isRecording {
                trailingButton(icon: "stop.circle.fill") {
                    Task {
                        if let text = await speech.stopDictation() {
                            draft = text
                            onDictated()
                        }
                    }
                }
                .foregroundStyle(.red)
                .accessibilityLabel("Зупинити диктування")
            } else if speech.isTranscribing {
                ProgressView()
                    .frame(width: 36, height: 36)
                    .accessibilityLabel("Розпізнавання…")
            } else if draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                Button {
                    Task {
                        let allowed = await speech.requestPermissions()
                        if allowed {
                            await speech.startDictation()
                        } else {
                            showsMicPrompt = true
                        }
                    }
                } label: {
                    Image(systemName: "mic")
                        .font(.system(size: 20))
                        .frame(width: 36, height: 44)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityIdentifier("dictateMessage")
                .accessibilityLabel("Диктувати")
            } else {
                trailingButton(icon: "arrow.up.circle.fill") { onSend() }
                    .disabled(!canSend)
                    .keyboardShortcut(.return, modifiers: .command)
                    .accessibilityIdentifier("sendChannelMessage")
                    .accessibilityLabel("Надіслати")
            }
        }
    }

    private func trailingButton(icon: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: icon)
                .font(.system(size: 36))
                .foregroundStyle(Color.accentColor)
        }
        .buttonStyle(.plain)
    }
}

/// Animated bars shown instead of the text field while dictation is recording.
private struct DictationWaveform: View {
    @State private var animate = false

    private let peakHeights: [CGFloat] = [10, 16, 22, 16, 10]

    var body: some View {
        HStack(spacing: 10) {
            Text("Слухаю…")
                .font(.subheadline)
                .foregroundStyle(.secondary)
                .padding(.leading, 16)

            Spacer(minLength: 0)

            HStack(alignment: .center, spacing: 3) {
                ForEach(0..<5, id: \.self) { index in
                    RoundedRectangle(cornerRadius: 2, style: .continuous)
                        .fill(Color.red)
                        .frame(width: 4, height: animate ? peakHeights[index] : 4)
                        .animation(
                            .easeInOut(duration: 0.45)
                                .repeatForever(autoreverses: true)
                                .delay(Double(index) * 0.08),
                            value: animate
                        )
                }
            }
            .padding(.trailing, 6)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .frame(minHeight: 44)
        .onAppear { animate = true }
        .onDisappear { animate = false }
    }
}
