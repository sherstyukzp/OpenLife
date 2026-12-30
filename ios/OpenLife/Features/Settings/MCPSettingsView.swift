import SwiftUI

struct MCPSettingsView: View {
    @Bindable var mcp: MCPSettingsStore

    var body: some View {
        Form {
            Section {
                HStack(alignment: .top, spacing: 12) {
                    Image(systemName: "point.3.connected.trianglepath.dotted")
                        .foregroundStyle(.white)
                        .frame(width: 30, height: 30)
                        .background(Color.teal)
                        .clipShape(RoundedRectangle(cornerRadius: 6, style: .continuous))
                    Text("Підключення stdio-клієнта на Mac через openlife mcp.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
                .padding(.vertical, 4)
            }
            .headerProminence(.increased)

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
            } header: {
                Text("Облікові дані")
            }

            Section {
                Button("Зберегти") {
                    mcp.save()
                }
                if mcp.hasKey {
                    Button("Видалити ключ", role: .destructive) {
                        mcp.removeKey()
                    }
                }
            }

            Section {
                Text(MCPSettingsStore.helpCopy)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
        .navigationTitle("MCP")
    }
}