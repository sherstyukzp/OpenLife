import SwiftUI

struct SettingsView: View {
    @Bindable var session: SessionStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var sync: SyncEngine
    @Bindable var store: LocalStore
    @Bindable private var models = ModelStore.shared
    @Environment(\.dismiss) private var dismiss

    @State private var showingConnect = false
    @State private var nluRuntimeStatus = NluEngine.shared.runtimeStatus

    var body: some View {
        NavigationStack {
            Form {
                accountSection
                hostSection
                syncSection
                modelsSection
                llmSection
                ownProviderSection
            }
            .navigationTitle("Налаштування")
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Закрити") { dismiss() }
                        .accessibilityIdentifier("closeSettings")
                }
            }
            .task {
                models.reloadInstalled()
                await refreshCommandNluStatus()
                await sync.probe(session: session)
                await llm.refreshLanConfig(baseURL: sync.lastHost, token: session.accessToken)
            }
            .onChange(of: models.isPulling) { _, pulling in
                guard !pulling else { return }
                Task { await refreshCommandNluStatus() }
            }
            .sheet(isPresented: $showingConnect) {
                ConnectView(
                    session: session,
                    onConnected: { showingConnect = false },
                    showOfflineEntry: false,
                    embeddedInSettings: true
                )
            }
        }
    }

    private var accountSection: some View {
        Section("Обліковий запис") {
            if session.isPaired {
                Text("Увійшли на домашній сервер.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                Button("Вийти", role: .destructive) { session.signOut() }
                    .accessibilityIdentifier("signOut")
            } else {
                Text("Локальний режим. Увійдіть або зареєструйтесь, щоб синхронізувати з сервером.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                Button("Увійти або зареєструватися") {
                    showingConnect = true
                }
                .accessibilityIdentifier("openAccountConnect")
            }
        }
    }

    private var hostSection: some View {
        Section {
            TextField(ServerUrlHints.lanPlaceholder, text: $session.lanURL)
                .textInputAutocapitalization(.never)
                .keyboardType(.URL)
                .accessibilityIdentifier("settingsLanURL")
            TextField(ServerUrlHints.tailscalePlaceholder, text: $session.tailscaleURL)
                .textInputAutocapitalization(.never)
                .keyboardType(.URL)
        } header: {
            Text("Сервер")
        } footer: {
            Text(ServerUrlHints.lanSupportingText)
        }
    }

    private var syncSection: some View {
        Section("Синхронізація") {
            LabeledContent("Черга") {
                Text("\(pendingCount) мутацій")
            }
            if let message = sync.lastMessage {
                Text(message).font(.footnote).foregroundStyle(.secondary)
            }
            Button(sync.isSyncing ? "Синхронізація…" : "Синхронізувати") {
                Task { await sync.syncNow(store: store, session: session) }
            }
            .disabled(sync.isSyncing)
        }
    }

    private var modelsSection: some View {
        Section("Моделі") {
            if models.installed.isEmpty {
                Text("Голосова й командна моделі ще не завантажені")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(models.installed) { item in
                    LabeledContent(item.kind) {
                        Text(item.version).font(.caption.monospaced())
                    }
                }
            }
            if let message = models.lastMessage {
                Text(message).font(.footnote).foregroundStyle(.secondary)
            }
            Button(models.isPulling ? "Завантаження…" : "Оновити з сервера") {
                Task { await models.pull(baseURL: sync.lastHost, token: session.accessToken) }
            }
            .disabled(models.isPulling)
            .accessibilityIdentifier("refreshModels")
            LabeledContent("Command NLU") {
                Text(nluRuntimeStatus)
                    .font(.caption)
                    .multilineTextAlignment(.trailing)
            }
        }
    }

    /// TacticMap-style picker: one explicit mode, no autofailover, MCP is not an option.
    private var llmSection: some View {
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
            if let error = llm.lastError {
                Text(error).font(.footnote).foregroundStyle(.red)
            }
        } header: {
            Text("Модель")
        } footer: {
            Text("Режим обираєте ви. Немає автоперемикання, якщо LAN чи вендор недоступні. MCP не є пунктом пікера.")
        }
    }

    private var ownProviderSection: some View {
        Group {
            if llm.mode == .ownProvider {
                Section("Власний провайдер") {
                    Picker("Вендор", selection: kindBinding) {
                        ForEach(OwnProviderKind.allCases) { kind in
                            Text(kind.title).tag(kind)
                        }
                    }
                    TextField("Base URL", text: $llm.ownBaseURL)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .autocorrectionDisabled()
                    TextField("Модель", text: $llm.ownModel)
                        .textInputAutocapitalization(.never)
                    SecureField(llm.ownKind.keyPlaceholder, text: $llm.keyDraft)
                    if llm.hasOwnKey {
                        Text("Ключ збережено в Keychain").font(.footnote).foregroundStyle(.secondary)
                    }
                    Button("Зберегти ключ") {
                        llm.saveOwnProvider()
                        Task { await pushKeyToHost() }
                    }
                    if llm.hasOwnKey {
                        Button("Видалити ключ", role: .destructive) { llm.removeOwnKey() }
                    }
                }
            }
        }
    }

    private var pendingCount: Int {
        (try? store.pendingCount()) ?? 0
    }

    private var lanSidecarLabel: String {
        switch llm.lanConfigEnabled {
        case true: return "ключ на LAN"
        case false: return "недоступний"
        case nil: return "не перевірено"
        }
    }

    private func pushKeyToHost() async {
        guard let host = sync.lastHost, let token = session.accessToken else { return }
        guard let key = KeychainStore.load(account: llm.ownKind.keychainAccount), !key.isEmpty else { return }
        do {
            _ = try await APIClient().putLlmKey(
                baseURL: host,
                token: token,
                body: LlmKeyRequest(
                    kind: llm.ownKind.rawValue,
                    baseURL: llm.ownBaseURL,
                    model: llm.ownModel,
                    apiKey: key
                )
            )
        } catch {
            llm.lastError = error.localizedDescription
        }
    }

    private var modeBinding: Binding<InferenceMode> {
        Binding(
            get: { llm.mode },
            set: { llm.setMode($0) }
        )
    }

    private var kindBinding: Binding<OwnProviderKind> {
        Binding(
            get: { llm.ownKind },
            set: { llm.setOwnKind($0) }
        )
    }

    private func refreshCommandNluStatus() async {
        await NluEngine.shared.refreshRuntime()
        nluRuntimeStatus = NluEngine.shared.runtimeStatus
    }
}