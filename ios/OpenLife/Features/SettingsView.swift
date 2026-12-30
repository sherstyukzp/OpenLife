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
    @State private var showingSignOutConfirm = false
    @State private var accountMe: UserMeResponse?

    var body: some View {
        NavigationStack {
            Form {
                accountSection
                modelsSection
                integrationsSection
                if showServerSection {
                    serverShortcutSection
                }
                developerSection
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
                await loadAccount()
            }
            .sheet(isPresented: $showingConnect) {
                AuthSheetView(session: session, mode: .login, onSuccess: {
                    showingConnect = false
                    Task { await loadAccount() }
                })
            }
            .sheet(isPresented: $showingServerSetup) {
                ServerSetupSheet(session: session)
            }
            .confirmationDialog(
                "Вийти з облікового запису?",
                isPresented: $showingSignOutConfirm,
                titleVisibility: .visible
            ) {
                Button("Вийти", role: .destructive) {
                    session.signOut()
                    accountMe = nil
                }
                Button("Скасувати", role: .cancel) {}
            } message: {
                Text(
                    "Локальні дані на пристрої залишаться. Синхронізація з сервером потребує повторного входу."
                )
            }
        }
    }

    private var showServerSection: Bool {
        !session.isPaired
    }

    private var accountSection: some View {
        Section("Обліковий запис") {
            if session.isPaired {
                if let accountMe {
                    Text(accountDisplayName(accountMe))
                    Text(accountMe.email)
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                } else {
                    ProgressView()
                }
                Button("Вийти", role: .destructive) {
                    showingSignOutConfirm = true
                }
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

    private func accountDisplayName(_ me: UserMeResponse) -> String {
        let name = me.displayName?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        return name.isEmpty ? me.email : name
    }

    @MainActor
    private func loadAccount() async {
        guard session.isPaired,
              let host = sync.lastHost,
              let token = session.accessToken
        else {
            accountMe = nil
            return
        }
        accountMe = try? await APIClient().usersMe(baseURL: host, token: token)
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

    private var developerSection: some View {
        Section {
            Toggle("Режим розробника", isOn: $developerMode.isEnabled)
                .accessibilityIdentifier("developerModeToggle")
        } header: {
            Text("Режим розробника")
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
                MCPSettingsView(session: session, sync: sync)
            } label: {
                OpenLifeSettingsRow(icon: "point.3.connected.trianglepath.dotted", title: "MCP", color: .teal)
            }
            .accessibilityIdentifier("mcpSettingsLink")
        } header: {
            Text("ШІ та інтеграції")
        }
    }
}