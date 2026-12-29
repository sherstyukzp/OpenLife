import SwiftUI

struct ConnectView: View {
    @Bindable var session: SessionStore
    var onConnected: () -> Void

    @State private var email = ""
    @State private var password = ""
    @State private var displayName = ""
    @State private var inviteCode = ""
    @State private var pairCode = ""
    @State private var busy = false
    @State private var tab: ConnectTab = .register
    /// `true` when `/v1/meta` says an admin already exists. `nil` if the host is unreachable.
    @State private var serverHasAdmin: Bool?
    private let client = APIClient()

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("http://openlife.local:8787", text: $session.lanURL)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .textContentType(.URL)
                        .autocorrectionDisabled()
                        .accessibilityIdentifier("serverAddress")
                        .accessibilityLabel("Адреса сервера")
                    TextField("http://openlife.tailnet.ts.net:8787", text: $session.tailscaleURL)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .textContentType(.URL)
                        .autocorrectionDisabled()
                        .accessibilityIdentifier("tailscaleURL")
                        .accessibilityLabel("Tailscale URL")
                } header: {
                    Text("Адреса сервера")
                } footer: {
                    Text("LAN або MagicDNS. Той самий `/v1`.")
                }

                Picker("Вхід", selection: $tab) {
                    ForEach(ConnectTab.allCases) { item in
                        Text(item.title).tag(item)
                    }
                }
                .pickerStyle(.segmented)
                .accessibilityIdentifier("connectTab")

                switch tab {
                case .register:
                    Section {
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
                        if showsInviteField {
                            TextField("Код запрошення", text: $inviteCode)
                                .textInputAutocapitalization(.characters)
                                .autocorrectionDisabled()
                                .accessibilityIdentifier("inviteCode")
                        }
                    } header: {
                        Text(registerHeader)
                    } footer: {
                        Text(registerFooter)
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
                    Section("Новий пристрій") {
                        TextField("Код pairing", text: $pairCode)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.numberPad)
                            .accessibilityIdentifier("pairCode")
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
                            Text(actionTitle)
                        }
                    }
                    .disabled(busy)
                    .accessibilityIdentifier("connectSubmit")
                    Button("Працювати офлайн") {
                        session.enterOfflineMode()
                        onConnected()
                    }
                    .accessibilityIdentifier("workOffline")
                } footer: {
                    Text("Повідомлення пишуться на пристрої. Синхронізація — коли хост reachable.")
                }
            }
            .navigationTitle("Підключення")
            .task {
                await refreshServerMeta()
            }
            .onChange(of: session.lanURL) { _, _ in
                Task { await refreshServerMeta() }
            }
            .onChange(of: session.tailscaleURL) { _, _ in
                Task { await refreshServerMeta() }
            }
        }
    }

    private var showsInviteField: Bool {
        serverHasAdmin != false
    }

    private var registerHeader: String {
        switch serverHasAdmin {
        case true:
            return "Реєстрація за запрошенням"
        case false:
            return "Перший користувач"
        case nil:
            return "Реєстрація"
        }
    }

    private var registerFooter: String {
        switch serverHasAdmin {
        case true:
            return "Сервер уже має адміністратора. Введіть код запрошення."
        case false:
            return "Ви перший користувач — код запрошення не потрібен."
        case nil:
            return "Перший користувач лишає код порожнім. Наступні вводять код від адміністратора."
        }
    }

    private var actionTitle: String {
        switch tab {
        case .register:
            return serverHasAdmin == true ? "Приєднатися" : "Зареєструватися"
        case .login:
            return ConnectTab.login.actionTitle
        case .pair:
            return ConnectTab.pair.actionTitle
        }
    }

    private func refreshServerMeta() async {
        let host = await client.firstReachableHost(session.candidateURLs())
        guard let host else {
            serverHasAdmin = nil
            return
        }
        do {
            let meta = try await client.meta(baseURL: host)
            if let hasAdmin = meta.hasAdmin {
                serverHasAdmin = hasAdmin
            } else if let setupRequired = meta.setupRequired {
                serverHasAdmin = !setupRequired
            } else {
                serverHasAdmin = nil
            }
        } catch {
            serverHasAdmin = nil
        }
    }

    private func submit() {
        busy = true
        session.saveHosts()
        session.lastError = nil
        Task {
            defer { busy = false }
            do {
                if tab == .register, serverHasAdmin == true {
                    let code = inviteCode.trimmingCharacters(in: .whitespacesAndNewlines)
                    if code.isEmpty {
                        session.lastError = "Потрібне запрошення адміністратора"
                        return
                    }
                }
                let host = await client.firstReachableHost(session.candidateURLs())
                guard let host else { throw APIClientError.unreachable }
                let tokens: TokenResponse
                switch tab {
                case .register:
                    tokens = try await client.register(
                        baseURL: host,
                        email: email,
                        password: password,
                        displayName: displayName.isEmpty ? nil : displayName,
                        inviteCode: inviteCode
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
        case .register: return "Зареєструватися"
        case .login: return "Увійти"
        case .pair: return "Привʼязати пристрій"
        }
    }
}
