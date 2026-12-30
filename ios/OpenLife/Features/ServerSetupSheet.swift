import SwiftUI

struct ServerSetupSheet: View {
    @Bindable var session: SessionStore
    @Environment(\.dismiss) private var dismiss

    @State private var pairCode = ""
    @State private var showAdvancedHelp = false
    @State private var busy = false

    private let client = APIClient()

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Picker("Підключення", selection: $session.serverContext) {
                        ForEach(ServerContext.allCases) { context in
                            Text(context.shortTitle).tag(context)
                        }
                    }
                    .pickerStyle(.inline)
                    .onChange(of: session.serverContext) { _, _ in
                        session.saveHosts()
                    }

                    TextField(session.serverContext.urlPlaceholder, text: $session.activeServerURL)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .textContentType(.URL)
                        .autocorrectionDisabled()
                        .accessibilityIdentifier("serverAddress")

                    Text(session.serverContext.supportingText)
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                } header: {
                    Text("Сервер OpenLife")
                }

                Section {
                    TextField("Код pairing", text: $pairCode)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.numberPad)
                        .accessibilityIdentifier("pairCode")
                    Button(busy ? "Привʼязка…" : "Привʼязати пристрій") {
                        pairDevice()
                    }
                    .disabled(busy || pairCode.trimmingCharacters(in: .whitespaces).isEmpty)
                    .accessibilityIdentifier("pairDevice")
                } header: {
                    Text("Привʼязати пристрій")
                } footer: {
                    Text("Код з Mac (openlife pair) для другого пристрою того ж користувача.")
                }

                if showAdvancedHelp {
                    Section("Детальніше") {
                        Text(ServerUrlHints.lanSupportingText)
                            .font(.footnote)
                        Text("Tailscale: одна мережа між Mac і телефоном. URL — як у веб-інтерфейсі Tailscale для вашого Mac, порт зазвичай 8787.")
                            .font(.footnote)
                    }
                } else {
                    Section {
                        Button("Пояснення Wi‑Fi та Tailscale") {
                            showAdvancedHelp = true
                        }
                        .font(.footnote)
                    }
                }

                if let error = session.lastError {
                    Section {
                        Text(error).foregroundStyle(.red)
                    }
                }
            }
            .navigationTitle("Сервер")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Готово") {
                        session.saveHosts()
                        dismiss()
                    }
                }
            }
        }
    }

    private func pairDevice() {
        busy = true
        session.saveHosts()
        session.lastError = nil
        Task {
            defer { busy = false }
            do {
                let candidates = session.candidateURLs()
                guard let host = await client.firstReachableHost(candidates) else {
                    throw APIClientError.unreachable
                }
                let tokens = try await client.pairComplete(
                    baseURL: host,
                    code: pairCode.trimmingCharacters(in: .whitespaces),
                    deviceId: session.deviceId,
                    deviceName: session.deviceName
                )
                session.applyTokens(access: tokens.accessToken, refresh: tokens.refreshToken)
                pairCode = ""
            } catch {
                session.lastError = error.localizedDescription
            }
        }
    }
}