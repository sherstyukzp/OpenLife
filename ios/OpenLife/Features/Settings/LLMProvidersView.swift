import SwiftUI

struct LLMProvidersView: View {
    @Bindable var llm: LLMSettingsStore
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine

    @State private var editingProfile: LLMProviderProfile?

    var body: some View {
        List {
            Section {
                Picker("Режим", selection: modeBinding) {
                    ForEach(InferenceMode.allCases) { mode in
                        Label(mode.title, systemImage: mode.systemImage).tag(mode)
                    }
                }
                .pickerStyle(.inline)
                .accessibilityIdentifier("llmModePicker")
                Text(llm.mode.subtitle)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                if llm.mode == .lanSidecar {
                    LabeledContent("Sidecar") {
                        Text(lanSidecarLabel)
                    }
                }
            } header: {
                Text("Активний режим")
            }

            if llm.mode == .ownProvider {
                Section {
                    ForEach(llm.profiles) { profile in
                        Button {
                            editingProfile = profile
                        } label: {
                            HStack {
                                VStack(alignment: .leading, spacing: 4) {
                                    Text(profile.displayName)
                                    Text(profile.kind.title)
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                }
                                Spacer()
                                if llm.activeProfileId == profile.id {
                                    Image(systemName: "checkmark.circle.fill")
                                        .foregroundStyle(.accent)
                                }
                            }
                        }
                    }
                    .onDelete(perform: deleteProfiles)

                    Button("Додати постачальника") {
                        let profile = LLMProviderProfile.makeDefault(kind: .openrouter)
                        llm.upsertProfile(profile)
                        llm.setActiveProfile(profile.id)
                        editingProfile = profile
                    }
                    .accessibilityIdentifier("addLLMProvider")
                } header: {
                    Text("Постачальники LLM")
                }
            }

            if let error = llm.lastError {
                Section {
                    Text(error).font(.footnote).foregroundStyle(.red)
                }
            }
        }
        .navigationTitle("Провайдери LLM")
        .sheet(item: $editingProfile) { profile in
            LLMProviderEditorView(
                llm: llm,
                session: session,
                sync: sync,
                profile: profile
            )
        }
        .task {
            await llm.refreshLanConfig(baseURL: sync.lastHost, token: session.accessToken)
        }
    }

    private var modeBinding: Binding<InferenceMode> {
        Binding(
            get: { llm.mode },
            set: { llm.setMode($0) }
        )
    }

    private var lanSidecarLabel: String {
        switch llm.lanConfigEnabled {
        case true: return "ключ на LAN"
        case false: return "недоступний"
        case nil: return "не перевірено"
        }
    }

    private func deleteProfiles(at offsets: IndexSet) {
        for index in offsets {
            let id = llm.profiles[index].id
            llm.removeProfile(id: id)
        }
    }
}

struct LLMProviderEditorView: View {
    @Bindable var llm: LLMSettingsStore
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine
    @State var profile: LLMProviderProfile

    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                TextField("Назва", text: $profile.displayName)
                Picker("Вендор", selection: $profile.kind) {
                    ForEach(OwnProviderKind.allCases) { kind in
                        Text(kind.title).tag(kind)
                    }
                }
                TextField("Base URL", text: $profile.baseURL)
                    .textInputAutocapitalization(.never)
                    .keyboardType(.URL)
                    .autocorrectionDisabled()
                TextField("Модель", text: $profile.model)
                    .textInputAutocapitalization(.never)
                SecureField(profile.kind.keyPlaceholder, text: $llm.keyDraft)
                if llm.hasKey(for: profile) {
                    Text("Ключ збережено в Keychain")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
                Button("Зберегти") {
                    llm.setActiveProfile(profile.id)
                    llm.ownKind = profile.kind
                    llm.ownBaseURL = profile.baseURL
                    llm.ownModel = profile.model
                    llm.upsertProfile(profile)
                    llm.saveOwnProvider()
                    Task { await pushKeyToHost() }
                    dismiss()
                }
                if llm.hasKey(for: profile) {
                    Button("Видалити ключ", role: .destructive) {
                        llm.setActiveProfile(profile.id)
                        llm.removeOwnKey()
                    }
                }
                Button("Використовувати для чату") {
                    llm.setActiveProfile(profile.id)
                    llm.setMode(.ownProvider)
                    dismiss()
                }
            }
            .navigationTitle("Постачальник LLM")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Закрити") { dismiss() }
                }
            }
            .onAppear {
                llm.setActiveProfile(profile.id)
            }
        }
    }

    private func pushKeyToHost() async {
        guard let host = sync.lastHost, let token = session.accessToken else { return }
        guard let key = KeychainStore.load(account: profile.keychainAccount), !key.isEmpty else { return }
        do {
            _ = try await APIClient().putLlmKey(
                baseURL: host,
                token: token,
                body: LlmKeyRequest(
                    kind: profile.kind.rawValue,
                    baseURL: profile.baseURL,
                    model: profile.model,
                    apiKey: key
                )
            )
        } catch {
            llm.lastError = error.localizedDescription
        }
    }
}

extension LLMProviderProfile: Hashable {
    func hash(into hasher: inout Hasher) {
        hasher.combine(id)
    }
}