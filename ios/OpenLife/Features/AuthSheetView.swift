import SwiftUI

struct AuthSheetView: View {
    @Bindable var session: SessionStore
    var mode: AuthSheetMode
    var onSuccess: () -> Void

    @Environment(\.dismiss) private var dismiss

    @State private var email = ""
    @State private var password = ""
    @State private var displayName = ""
    @State private var busy = false

    private let client = APIClient()

    var body: some View {
        NavigationStack {
            Form {
                if mode == .register {
                    Section("Реєстрація") {
                        TextField("Імʼя", text: $displayName)
                            .textContentType(.name)
                            .accessibilityIdentifier("displayName")
                        TextField("Email", text: $email)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.emailAddress)
                            .textContentType(.emailAddress)
                            .accessibilityIdentifier("email")
                        SecureField("Пароль", text: $password)
                            .textContentType(.newPassword)
                            .accessibilityIdentifier("password")
                    }
                } else {
                    Section("Вхід") {
                        TextField("Email", text: $email)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.emailAddress)
                            .textContentType(.username)
                            .accessibilityIdentifier("email")
                        SecureField("Пароль", text: $password)
                            .textContentType(.password)
                            .accessibilityIdentifier("password")
                    }
                }

                if let error = session.lastError {
                    Section {
                        Text(error).foregroundStyle(.red)
                    }
                }

                Section {
                    Button(action: submit) {
                        if busy {
                            ProgressView()
                        } else {
                            Text(mode == .register ? "Зареєструватися" : "Увійти")
                        }
                    }
                    .disabled(busy)
                    .accessibilityIdentifier("connectSubmit")
                } footer: {
                    Text("Перед входом вкажіть адресу сервера в меню ⚙️ зверху справа.")
                }
            }
            .navigationTitle(mode == .register ? "Реєстрація" : "Вхід")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Скасувати") { dismiss() }
                }
            }
        }
        .presentationDetents([.medium, .large])
    }

    private func submit() {
        busy = true
        session.saveHosts()
        session.lastError = nil
        Task {
            defer { busy = false }
            do {
                let candidates = session.candidateURLs()
                guard !candidates.isEmpty else {
                    throw APIClientError.unreachable
                }
                let host = await client.firstReachableHost(candidates)
                guard let host else { throw APIClientError.unreachable }
                let tokens: TokenResponse
                switch mode {
                case .register:
                    tokens = try await client.register(
                        baseURL: host,
                        email: email,
                        password: password,
                        displayName: displayName.isEmpty ? nil : displayName
                    )
                case .login:
                    tokens = try await client.login(baseURL: host, email: email, password: password)
                }
                session.applyTokens(access: tokens.accessToken, refresh: tokens.refreshToken)
                onSuccess()
            } catch {
                if session.candidateURLs().isEmpty {
                    session.lastError = "Спочатку вкажіть адресу сервера в ⚙️ (домашня мережа або Tailscale)."
                } else {
                    session.lastError = error.localizedDescription
                }
            }
        }
    }
}