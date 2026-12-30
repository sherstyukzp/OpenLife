import SwiftUI

/// Chat-only assistant switcher (TacticMap `AssistantProviderModelPicker`).
/// Command-model "Використати" stays out of Settings.
struct ChatAssistantPicker: View {
    @Bindable var llm: LLMSettingsStore
    var hostReachable: Bool
    var isPaired: Bool
    var onAddProvider: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            Menu {
                Section("На пристрої") {
                    Button {
                        llm.setMode(.onDevice)
                    } label: {
                        providerLabel("На пристрої", selected: llm.mode == .onDevice)
                    }
                    if isPaired {
                        Button {
                            llm.setMode(.lanSidecar)
                        } label: {
                            providerLabel("LAN", selected: llm.mode == .lanSidecar)
                        }
                    }
                }
                let remotes = llm.profiles.filter { llm.hasKey(for: $0) }
                if !remotes.isEmpty {
                    Section("Постачальники") {
                        ForEach(remotes) { profile in
                            Button {
                                llm.setActiveProfile(profile.id)
                                llm.setMode(.ownProvider)
                            } label: {
                                providerLabel(
                                    profile.displayName,
                                    selected: llm.mode == .ownProvider && llm.activeProfileId == profile.id
                                )
                            }
                        }
                    }
                }
                Divider()
                Button("Додати постачальника…", action: onAddProvider)
            } label: {
                chip
            }
            .accessibilityIdentifier("chatAssistantPicker")
            .accessibilityLabel("Асистент")
            Spacer(minLength: 0)
        }
        .padding(.horizontal)
        .padding(.top, 8)
    }

    private var chip: some View {
        HStack(spacing: 6) {
            Image(systemName: llm.mode == .onDevice ? "iphone" : "cpu")
            Text(title)
                .lineLimit(1)
            Image(systemName: "chevron.up.chevron.down")
                .font(.caption2)
                .foregroundStyle(.secondary)
        }
        .font(.subheadline.weight(.medium))
        .padding(.horizontal, 12)
        .padding(.vertical, 7)
        .background(.ultraThinMaterial, in: Capsule())
    }

    private var title: String {
        switch llm.mode {
        case .onDevice:
            return "На пристрої"
        case .lanSidecar:
            return hostReachable ? "LAN" : "LAN (немає хоста)"
        case .ownProvider:
            return llm.activeProfile?.displayName ?? "Власний провайдер"
        }
    }

    @ViewBuilder
    private func providerLabel(_ title: String, selected: Bool) -> some View {
        if selected {
            Label(title, systemImage: "checkmark")
        } else {
            Text(title)
        }
    }
}
