import SwiftUI

struct LLMProvidersView: View {
    @Bindable var llm: LLMSettingsStore
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine

    @State private var editingProfile: LLMProviderProfile?

    var body: some View {
        Form {
            Section {
                Text(
                    "Додайте API-ключі або локальні OpenAI-сумісні сервери. Ключі лишаються на пристрої."
                )
                .font(.footnote)
                .foregroundStyle(.secondary)
            }

            Section {
                if llm.profiles.isEmpty {
                    Text("Постачальників ще немає. Натисніть +, щоб додати.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                } else {
                    ForEach(llm.profiles) { profile in
                        Button {
                            editingProfile = profile
                        } label: {
                            providerRow(profile)
                        }
                    }
                    .onDelete(perform: deleteProfiles)
                }
            } header: {
                Text("Постачальники")
            } footer: {
                Text("Кілька ендпоінтів, один активний у чаті. Закрити без «Зберегти» нічого не записує.")
            }

            if let error = llm.lastError {
                Section {
                    Text(error).font(.footnote).foregroundStyle(.red)
                }
            }
        }
        .navigationTitle("Постачальник LLM")
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Menu {
                    ForEach(OwnProviderKind.allCases) { kind in
                        Button(kind.title) {
                            editingProfile = LLMProviderProfile.makeDefault(kind: kind)
                        }
                    }
                } label: {
                    Image(systemName: "plus")
                }
                .accessibilityIdentifier("addLLMProvider")
            }
        }
        .sheet(item: $editingProfile) { profile in
            LLMProviderEditorView(
                llm: llm,
                session: session,
                sync: sync,
                profile: profile,
                isNew: !llm.profiles.contains { $0.id == profile.id }
            )
        }
    }

    private func providerRow(_ profile: LLMProviderProfile) -> some View {
        let active = llm.activeProfileId == profile.id && llm.mode == .ownProvider
        return HStack {
            VStack(alignment: .leading, spacing: 2) {
                Text(profile.displayName)
                    .foregroundStyle(.primary)
                if !profile.model.isEmpty {
                    Text(profile.model)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                } else if !profile.baseURL.isEmpty, profile.kind == .custom {
                    Text(profile.baseURL)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }
            }
            Spacer()
            if active {
                Text("Активний")
                    .font(.caption2.weight(.semibold))
                    .padding(.horizontal, 8)
                    .padding(.vertical, 2)
                    .background(Color.accentColor.opacity(0.15), in: Capsule())
            }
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
    var isNew: Bool

    @Environment(\.dismiss) private var dismiss
    @State private var showKey = false
    @State private var availableModels: [String] = []
    @State private var modelsError: String?
    @State private var isLookingUp = false
    @State private var lookupTask: Task<Void, Never>?

    var body: some View {
        NavigationStack {
            Form {
                if llm.hasKey(for: profile) {
                    Section {
                        Toggle("Використовувати для чату", isOn: useForChat)
                    }
                }

                Section {
                    SecureField(profile.kind.keyPlaceholder, text: $llm.keyDraft)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    Button {
                        showKey.toggle()
                    } label: {
                        Label(showKey ? "Приховати ключ" : "Показати ключ", systemImage: showKey ? "eye.slash" : "eye")
                    }
                    if showKey, !llm.keyDraft.isEmpty {
                        Text(llm.keyDraft)
                            .font(.footnote.monospaced())
                            .foregroundStyle(.secondary)
                            .textSelection(.enabled)
                    }
                    if llm.hasKey(for: profile) {
                        Text("Ключ збережено в Keychain")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }
                } header: {
                    Text("Ключ API")
                } footer: {
                    Text("Спочатку введіть ключ — тоді з’явиться список моделей.")
                }

                if canLookupModels {
                    Section {
                        TextField("Назва", text: $profile.displayName)
                        Picker("Вендор", selection: $profile.kind) {
                            ForEach(OwnProviderKind.allCases) { kind in
                                Text(kind.title).tag(kind)
                            }
                        }
                        if profile.kind == .custom {
                            TextField("Base URL", text: $profile.baseURL)
                                .textInputAutocapitalization(.never)
                                .keyboardType(.URL)
                                .autocorrectionDisabled()
                        }
                        if isLookingUp {
                            HStack {
                                ProgressView()
                                Text("Завантаження моделей…")
                                    .foregroundStyle(.secondary)
                            }
                        } else if !availableModels.isEmpty {
                            Picker("Модель", selection: $profile.model) {
                                Text("Оберіть модель").tag("")
                                ForEach(availableModels, id: \.self) { id in
                                    Text(id).tag(id)
                                }
                            }
                        } else {
                            TextField("Модель", text: $profile.model)
                                .textInputAutocapitalization(.never)
                        }
                        if let modelsError {
                            Text(modelsError)
                                .font(.footnote)
                                .foregroundStyle(.red)
                        }
                    } header: {
                        Text("Параметри")
                    }
                }

                Section {
                    Button("Зберегти") {
                        save()
                    }
                    .disabled(!canSave)
                    .accessibilityIdentifier("saveLLMProvider")
                    if llm.hasKey(for: profile) {
                        Button("Видалити ключ", role: .destructive) {
                            llm.removeOwnKey()
                        }
                    }
                }
            }
            .navigationTitle(isNew ? "Новий постачальник" : profile.displayName)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Закрити") { dismiss() }
                }
            }
            .onChange(of: llm.keyDraft) { _, _ in
                scheduleModelLookup()
            }
            .onChange(of: profile.kind) { _, newKind in
                if profile.baseURL.isEmpty || OwnProviderKind.allCases.contains(where: { $0.defaultBaseURL == profile.baseURL }) {
                    profile.baseURL = newKind.defaultBaseURL
                }
                scheduleModelLookup()
            }
            .onChange(of: profile.baseURL) { _, _ in
                scheduleModelLookup()
            }
            .onAppear {
                llm.keyDraft = ""
                if canLookupModels {
                    scheduleModelLookup()
                }
            }
            .onDisappear {
                lookupTask?.cancel()
            }
        }
    }

    private var effectiveKey: String {
        let draft = llm.keyDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        if !draft.isEmpty { return draft }
        return KeychainStore.load(account: profile.keychainAccount) ?? ""
    }

    private var canLookupModels: Bool {
        !effectiveKey.isEmpty
    }

    private var canSave: Bool {
        !profile.displayName.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && canLookupModels
    }

    private var useForChat: Binding<Bool> {
        Binding(
            get: {
                llm.mode == .ownProvider && llm.activeProfileId == profile.id
            },
            set: { enabled in
                if enabled {
                    llm.setActiveProfile(profile.id)
                    llm.setMode(.ownProvider)
                }
            }
        )
    }

    private func save() {
        let trimmedName = profile.displayName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedName.isEmpty, canLookupModels else { return }
        profile.displayName = trimmedName
        profile.baseURL = LLMURL.normalize(profile.baseURL)
        llm.upsertProfile(profile)
        llm.setActiveProfile(profile.id)
        llm.ownKind = profile.kind
        llm.ownBaseURL = profile.baseURL
        llm.ownModel = profile.model
        llm.saveOwnProvider()
        Task { await pushKeyToHost() }
        dismiss()
    }

    private func scheduleModelLookup() {
        lookupTask?.cancel()
        guard canLookupModels else {
            availableModels = []
            modelsError = nil
            isLookingUp = false
            return
        }
        lookupTask = Task {
            try? await Task.sleep(for: .milliseconds(400))
            guard !Task.isCancelled else { return }
            await lookupModels()
        }
    }

    @MainActor
    private func lookupModels() async {
        isLookingUp = true
        modelsError = nil
        do {
            let models = try await ProviderChatClient().listModels(
                kind: profile.kind,
                baseURL: profile.baseURL,
                apiKey: effectiveKey
            )
            guard !Task.isCancelled else { return }
            availableModels = models
            if profile.model.isEmpty, let first = models.first {
                profile.model = first
            }
        } catch {
            guard !Task.isCancelled else { return }
            availableModels = []
            modelsError = error.localizedDescription
        }
        isLookingUp = false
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
