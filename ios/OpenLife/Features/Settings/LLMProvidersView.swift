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
                Text("Кілька ендпоінтів, один активний у чаті.")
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
                            let profile = LLMProviderProfile.makeDefault(kind: kind)
                            llm.upsertProfile(profile)
                            llm.setActiveProfile(profile.id)
                            editingProfile = profile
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
                profile: profile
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

    @Environment(\.dismiss) private var dismiss
    @State private var showKey = false

    var body: some View {
        NavigationStack {
            Form {
                if llm.hasKey(for: profile) {
                    Section {
                        Toggle("Використовувати для чату", isOn: useForChat)
                    }
                }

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
                    TextField("Модель", text: $profile.model)
                        .textInputAutocapitalization(.never)
                } header: {
                    Text("Параметри")
                }

                Section {
                    Group {
                        if showKey {
                            TextField(profile.kind.keyPlaceholder, text: $llm.keyDraft)
                        } else {
                            SecureField(profile.kind.keyPlaceholder, text: $llm.keyDraft)
                        }
                    }
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    Button {
                        showKey.toggle()
                    } label: {
                        Label(showKey ? "Приховати ключ" : "Показати ключ", systemImage: showKey ? "eye.slash" : "eye")
                    }
                    if llm.hasKey(for: profile) {
                        Text("Ключ збережено в Keychain")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }
                } header: {
                    Text("Ключ API")
                }

                Section {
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
                }
            }
            .navigationTitle(profile.displayName)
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