import SwiftUI

struct ConnectView: View {
    @Bindable var session: SessionStore
    var onConnected: () -> Void

    @State private var email = ""
    @State private var password = ""
    @State private var displayName = ""
    @State private var pairCode = ""
    @State private var busy = false
    @State private var tab: ConnectTab = .register
    private let client = APIClient()

    var body: some View {
        NavigationStack {
            Form {
                Section("Хост") {
                    TextField("LAN URL", text: $session.lanURL)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .autocorrectionDisabled()
                    TextField("Tailscale URL (необовʼязково)", text: $session.tailscaleURL)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .autocorrectionDisabled()
                    Text("Спочатку mDNS `openlife.local:8787`, інакше MagicDNS. Той самий `/v1`.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }

                Picker("Вхід", selection: $tab) {
                    ForEach(ConnectTab.allCases) { item in
                        Text(item.title).tag(item)
                    }
                }
                .pickerStyle(.segmented)

                switch tab {
                case .register:
                    Section("Створити дім") {
                        TextField("Імʼя", text: $displayName)
                        TextField("Email", text: $email)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.emailAddress)
                        SecureField("Пароль", text: $password)
                    }
                case .login:
                    Section("Увійти") {
                        TextField("Email", text: $email)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.emailAddress)
                        SecureField("Пароль", text: $password)
                    }
                case .pair:
                    Section("Новий пристрій") {
                        TextField("Код pairing", text: $pairCode)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.numberPad)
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
                    Button("Працювати офлайн") {
                        session.enterOfflineMode()
                        onConnected()
                    }
                    .accessibilityIdentifier("workOffline")
                } footer: {
                    Text("Задачі пишуться в локальний SQLite одразу. Синхронізація — коли хост reachable.")
                }
            }
            .navigationTitle("OpenLife")
        }
    }

    private func submit() {
        busy = true
        session.saveHosts()
        session.lastError = nil
        Task {
            defer { busy = false }
            do {
                let host = await client.firstReachableHost(session.candidateURLs())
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
                session.lastError = error.localizedDescription
            }
        }
    }
}

private enum ConnectTab: String, CaseIterable, Identifiable {
    case register
    case login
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
        case .register: return "Створити дім"
        case .login: return "Увійти"
        case .pair: return "Привʼязати пристрій"
        }
    }
}
