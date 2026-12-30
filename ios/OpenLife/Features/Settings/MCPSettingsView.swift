import SwiftUI

struct MCPSettingsView: View {
    @Bindable var mcp: MCPSettingsStore

    var body: some View {
        Form {
            Section {
                TextField("OPENLIFE_URL", text: $mcp.baseURL)
                    .textInputAutocapitalization(.never)
                    .keyboardType(.URL)
                    .autocorrectionDisabled()
                    .accessibilityIdentifier("mcpBaseURL")
                SecureField("OPENLIFE_API_KEY", text: $mcp.keyDraft)
                    .accessibilityIdentifier("mcpApiKey")
                if mcp.hasKey {
                    Text("Ключ збережено в Keychain")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
                Button("Зберегти") {
                    mcp.save()
                }
                if mcp.hasKey {
                    Button("Видалити ключ", role: .destructive) {
                        mcp.removeKey()
                    }
                }
            } header: {
                Text("MCP")
            } footer: {
                Text(MCPSettingsStore.helpCopy)
            }
        }
        .navigationTitle("MCP")
    }
}