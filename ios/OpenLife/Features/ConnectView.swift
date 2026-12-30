import SwiftUI

struct ConnectView: View {
    @Bindable var session: SessionStore
    var onConnected: () -> Void
    var showOfflineEntry: Bool = true
    var embeddedInSettings: Bool = false

    @State private var email = ""
    @State private var password = ""
    @State private var displayName = ""
    @State private var pairCode = ""
    @State private var busy = false
    @State private var tab: ConnectTab = .login
    private let client = APIClient()

    var body: some View {
        NavigationStack {
            Form {
                if !embeddedInSettings {
                    Section {
                        Text("Вітаємо в OpenLife")
                            .font(.title2.bold())
                        Text("Підключіть домашній сервер для синхронізації або працюйте локально на пристрої.")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }
                }

                Section {
                    TextField(ServerUrlHints.lanPlaceholder, text: $session.lanURL)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .textContentType(.URL)
                        .autocorrectionDisabled()
                        .accessibilityIdentifier("serverAddress")
                        .accessibilityLabel("Адреса в Wi‑Fi / LAN")
                    TextField(ServerUrlHints.tailscalePlaceholder, text: $session.tailscaleURL)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .textContentType(.URL)
                        .autocorrectionDisabled()
                        .accessibilityIdentifier("tailscaleURL")
                        .accessibilityLabel("Tailscale URL")
                } header: {
                    Text("Сервер")
                } footer: {
                    Text(ServerUrlHints.lanSupportingText + " Tailscale — той самий /v1 API.")
                }

                Section {
                    Picker("Обліковий запис", selection: $tab) {
                        ForEach(ConnectTab.allCases) { item in
                            Text(item.title).tag(item)
                        }
                    }
                    .pickerStyle(.segmented)
                    .accessibilityIdentifier("connectTab")
                }

                switch tab {
                case .register:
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
                case .login:
                    Section("Увійти") {
                        TextField("Email", text: $email)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.emailAddress)
                            .textContentType(.username)
                            .accessibilityIdentifier("email")
                        SecureField("Пароль", text: $password)
                            .textContentType(.password)
                            .accessibilityIdentifier("password")
                    }
                case .pair:
                    Section {
                        TextField("Код pairing", text: $pairCode)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.numberPad)
                            .accessibilityIdentifier("pairCode")
                    } header: {
                        Text("Новий пристрій")
                    } footer: {
                        Text("Код pairing з CLI на Mac для другого пристрою того ж користувача.")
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
                            Text(tab.actionTitle)
                        }
                    }
                    .disabled(busy)
                    .accessibilityIdentifier("connectSubmit")
                    if showOfflineEntry {
                        Button("Працювати офлайн") {
                            session.enterOfflineMode()
                            onConnected()
                        }
                        .accessibilityIdentifier("workOffline")
                    }
                } footer: {
                    if showOfflineEntry {
                        Text("Записи лишаються на пристрої. Синхронізація — коли сервер доступний.")
                    }
                }
            }
            .navigationTitle(embeddedInSettings ? "Обліковий запис" : "OpenLife")
        }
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
                switch tab {
                case .register:
                    tokens = try await client.register(
                        baseURL: host,
                        email: email,
                        password: password,
                        displayName: displayName.isEmpty ? nil : displayName
                    )
                case .login:
                    tokens = try await client.login(baseURL: host, email: email, password: password)
                case .pair:
                    tokens = try await client.pairComplete(
                        baseURL: host,
                        code: pairCode.trimmingCharacters(in: .whitespaces),
                        deviceId: session.deviceId,
                        deviceName: session.deviceName
                    )
                }
                session.applyTokens(access: tokens.accessToken, refresh: tokens.refreshToken)
                onConnected()
            } catch {
                if session.candidateURLs().isEmpty {
                    session.lastError =
                        "Вкажіть адресу сервера (IP Mac у Wi‑Fi або openlife.local)."
                } else {
                    session.lastError = error.localizedDescription
                }
            }
        }
    }
}

private enum ConnectTab: String, CaseIterable, Identifiable {
    case login
    case register
    case pair

    var id: String { rawValue }

    var title: String {
        switch self {
        case .register: return "Реєстрація"
        case .login: return "Вхід"
        case .pair: return "Pairing"
        }
    }

    var actionTitle: String {
        switch self {
        case .register: return "Зареєструватися"
        case .login: return "Увійти"
        case .pair: return "Привʼязати пристрій"
        }
    }
}