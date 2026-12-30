import SwiftUI

struct SettingsView: View {
    @Bindable var session: SessionStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var sync: SyncEngine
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
            NavigationLink {
                LLMProvidersView(llm: llm, session: session, sync: sync)
            } label: {
                OpenLifeSettingsRow(icon: "brain.head.profile", title: "Постачальник LLM", color: .purple)
            }
            .accessibilityIdentifier("llmProvidersLink")
            NavigationLink {
                MCPSettingsView(mcp: mcp)
            } label: {
                OpenLifeSettingsRow(icon: "point.3.connected.trianglepath.dotted", title: "MCP", color: .teal)
            }
            .accessibilityIdentifier("mcpSettingsLink")
        } header: {
            Text("ШІ та інтеграції")
        }
    }

}