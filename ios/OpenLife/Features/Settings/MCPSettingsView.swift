import SwiftUI

struct MCPSettingsView: View {
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine

    @State private var mcpURL: String = ""
    @State private var didCopyURL = false

    var body: some View {
        Form {
            Section {
                Text(
                    "API-ключі дозволяють зовнішнім застосункам (Claude, Cursor…) працювати з вашими даними OpenLife."
                )
                .font(.footnote)
                .foregroundStyle(.secondary)
            }

            Section {
                HStack {
                    Text(displayMCPURL)
                        .font(.callout.monospaced())
                        .textSelection(.enabled)
                        .lineLimit(2)
                    Spacer()
                    Button {
                        UIPasteboard.general.string = displayMCPURL
                        didCopyURL = true
                    } label: {
                        Image(systemName: didCopyURL ? "checkmark" : "doc.on.doc")
                    }
                    .buttonStyle(.borderless)
                    .accessibilityLabel("Скопіювати MCP URL")
                }
            } header: {
                Text("MCP server URL")
            } footer: {
                Text("Лише домашній LAN/Tailscale хост — без окремого MCP-домену.")
            }

            MCPAPIKeysSection(session: session, sync: sync)

            Section {
                Text("1. Створіть ключ і скопіюйте секрет (показується один раз).")
                Text("2. У клієнті додайте MCP з URL вище.")
                Text("3. Заголовок X-API-Key: ваш_ключ")
            } header: {
                Text("Як користуватися")
            }
        }
        .navigationTitle("OpenLife MCP")
        .task {
            await resolveMCPURL()
        }
        .task(id: didCopyURL) {
            guard didCopyURL else { return }
            try? await Task.sleep(for: .seconds(2))
            didCopyURL = false
        }
    }

    private var displayMCPURL: String {
        if !mcpURL.isEmpty { return mcpURL }
        return builtLANURL
    }

    private var builtLANURL: String {
        guard let host = sync.lastHost, !host.isEmpty else {
            return "http://openlife.local:8787/v1/mcp"
        }
        return "\(host)/v1/mcp"
    }

    private func resolveMCPURL() async {
        guard let host = sync.lastHost else {
            mcpURL = builtLANURL
            return
        }
        if let meta = try? await APIClient().meta(baseURL: host),
           let url = meta.mcpURL, !url.isEmpty
        {
            mcpURL = url
        } else {
            mcpURL = builtLANURL
        }
    }
}

struct MCPAPIKeysSection: View {
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine

    @State private var keys: [ApiKeyListItem] = []
    @State private var isLoading = false
    @State private var errorMessage: String?
    @State private var showsCreate = false
    @State private var newKeyName = ""
    @State private var createdSecret: String?

    var body: some View {
        Section {
            if session.accessToken == nil {
                Text("Увійдіть, щоб керувати API-ключами для зовнішніх MCP-клієнтів.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } else if isLoading, keys.isEmpty {
                HStack(spacing: 8) {
                    ProgressView()
                    Text("Завантаження…")
                        .foregroundStyle(.secondary)
                }
            } else if activeKeys.isEmpty {
                Text("Ключів ще немає. Створіть ключ для Claude Desktop або інших MCP-клієнтів.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(activeKeys) { key in
                    VStack(alignment: .leading, spacing: 4) {
                        Text(key.name)
                            .font(.subheadline.weight(.medium))
                        Text(key.keyPreview)
                            .font(.caption.monospaced())
                            .foregroundStyle(.secondary)
                    }
                    .swipeActions(edge: .trailing) {
                        Button("Скасувати", role: .destructive) {
                            Task { await revoke(key) }
                        }
                    }
                }
            }

            if let errorMessage {
                Text(errorMessage)
                    .font(.caption)
                    .foregroundStyle(.red)
            }

            if session.accessToken != nil {
                Button {
                    newKeyName = ""
                    showsCreate = true
                } label: {
                    Label("Створити API key", systemImage: "plus")
                }
                .accessibilityIdentifier("mcpCreateApiKey")
            }
        } header: {
            Text("API keys")
        } footer: {
            Text("Ключі автентифікують MCP-клієнтів через заголовок X-API-Key. Секрет показується лише один раз.")
        }
        .task { await reload() }
        .refreshable { await reload() }
        .alert("Новий API key", isPresented: $showsCreate) {
            TextField("Назва", text: $newKeyName)
            Button("Створити") { Task { await create() } }
            Button("Скасувати", role: .cancel) {}
        } message: {
            Text("Наприклад «Claude Desktop».")
        }
        .alert("Скопіюйте API key", isPresented: Binding(
            get: { createdSecret != nil },
            set: { if !$0 { createdSecret = nil } }
        )) {
            Button("Скопіювати") {
                if let createdSecret {
                    UIPasteboard.general.string = createdSecret
                }
            }
            Button("Готово", role: .cancel) { createdSecret = nil }
        } message: {
            if let createdSecret {
                Text(createdSecret)
            }
        }
    }

    private var activeKeys: [ApiKeyListItem] {
        keys.filter { $0.revokedAt == nil }
    }

    @MainActor
    private func reload() async {
        guard let host = sync.lastHost, let token = session.accessToken else {
            keys = []
            return
        }
        isLoading = true
        errorMessage = nil
        defer { isLoading = false }
        do {
            keys = try await APIClient().listApiKeys(baseURL: host, token: token)
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    @MainActor
    private func create() async {
        guard let host = sync.lastHost, let token = session.accessToken else { return }
        let name = newKeyName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty else { return }
        errorMessage = nil
        do {
            let response = try await APIClient().createApiKey(baseURL: host, token: token, name: name)
            createdSecret = response.key
            await reload()
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    @MainActor
    private func revoke(_ key: ApiKeyListItem) async {
        guard let host = sync.lastHost, let token = session.accessToken else { return }
        errorMessage = nil
        do {
            try await APIClient().revokeApiKey(baseURL: host, token: token, id: key.id)
            await reload()
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}