import SwiftUI

struct SettingsView: View {
    @Bindable var session: SessionStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var sync: SyncEngine
    @Bindable var store: LocalStore
    @Bindable var developerMode: DeveloperModeStore
    @Bindable var mcp: MCPSettingsStore
    @Environment(\.dismiss) private var dismiss

    @State private var showingConnect = false
    @State private var showingServerSetup = false

    var body: some View {
        NavigationStack {
            Form {
                accountSection
                if showServerSection {
                    serverShortcutSection
                }
                syncStatusSection
                modelsSection
                workModeSection
                integrationsSection
            }
            .navigationTitle("Налаштування")
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Закрити") { dismiss() }
                        .accessibilityIdentifier("closeSettings")
                }
            }
            .task {
                await sync.probe(session: session)
                await llm.refreshLanConfig(baseURL: sync.lastHost, token: session.accessToken)
                if session.isPaired {
                    await sync.syncNow(store: store, session: session)
                }
            }
            .sheet(isPresented: $showingConnect) {
                AuthSheetView(session: session, mode: .login, onSuccess: { showingConnect = false })
            }
            .sheet(isPresented: $showingServerSetup) {
                ServerSetupSheet(session: session)
            }
        }
    }

    private var showServerSection: Bool {
        !session.isPaired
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

    private var serverShortcutSection: some View {
        Section {
            Button("Адреса сервера та pairing") {
                showingServerSetup = true
            }
        } header: {
            Text("Сервер")
        }
    }

    private var syncStatusSection: some View {
        Section {
            HStack(spacing: 8) {
                Circle()
                    .fill(sync.hostReachable ? Color.green : Color.orange)
                    .frame(width: 8, height: 8)
                Text(sync.hostReachable ? "Хост доступний" : "Офлайн / хост недоступний")
                Spacer()
                if sync.isSyncing {
                    ProgressView()
                }
            }
            if let message = sync.lastMessage {
                Text(message).font(.footnote).foregroundStyle(.secondary)
            }
            if pendingCount > 0 {
                Text("У черзі \(pendingCount) змін")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
            Button("Оновити зараз") {
                Task { await sync.syncNow(store: store, session: session) }
            }
            .disabled(sync.isSyncing)
            .accessibilityIdentifier("syncRefresh")
        } header: {
            Text("Синхронізація")
        }
    }

    private var modelsSection: some View {
        Section("Моделі") {
            NavigationLink("Голосові моделі") {
                VoiceModelsView(session: session, sync: sync)
            }
            .accessibilityIdentifier("voiceModelsLink")
            NavigationLink("Командні моделі") {
                CommandModelsView(session: session, sync: sync)
            }
            .accessibilityIdentifier("commandModelsLink")
        }
    }

    private var workModeSection: some View {
        Section {
            Toggle("Режим розробника", isOn: $developerMode.isEnabled)
                .accessibilityIdentifier("developerModeToggle")
        } header: {
            Text("Режим роботи")
        } footer: {
            Text("Після відповіді моделі на пристрої запитує, чи результат був правильним — для збору зворотного звʼязку.")
        }
    }

    private var integrationsSection: some View {
        Section {
            NavigationLink("Провайдери LLM") {
                LLMProvidersView(llm: llm, session: session, sync: sync)
            }
            .accessibilityIdentifier("llmProvidersLink")
            NavigationLink("MCP") {
                MCPSettingsView(mcp: mcp)
            }
            .accessibilityIdentifier("mcpSettingsLink")
        } header: {
            Text("ШІ та інтеграції")
        }
    }

    private var pendingCount: Int {
        (try? store.pendingCount()) ?? 0
    }
}