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
    @State private var householdHasAdmin: Bool?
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
                    Section {
                        TextField("Імʼя", text: $displayName)
                        TextField("Email", text: $email)
                            .textInputAutocapitalization(.never)
                            .keyboardType(.emailAddress)
                        SecureField("Пароль", text: $password)
                        TextField("Код запрошення", text: $inviteCode)
                            .textInputAutocapitalization(.characters)
                            .autocorrectionDisabled()
                            .accessibilityIdentifier("inviteCode")
                    } header: {
                        Text(householdHasAdmin == true ? "Приєднатися до дому" : "Створити дім")
                    } footer: {
                        Text(registerFooter)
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
                            Text(actionTitle)
                        }
                    }
                    .disabled(busy)
                    Button("Працювати офлайн") {
                        session.enterOfflineMode()
                        onConnected()
                    }
                    .accessibilityIdentifier("workOffline")
                } footer: {
                    Text("Повідомлення пишуться на пристрої. Синхронізація — коли хост reachable.")
                }
            }
            .navigationTitle("OpenLife")
            .task {
                await refreshHousehold()
            }
            .onChange(of: session.lanURL) { _, _ in
                Task { await refreshHousehold() }
            }
        }
    }

    private var registerFooter: String {
        switch householdHasAdmin {
        case true:
            return "Дім уже створено. Введіть код запрошення від адміністратора."
        case false:
            return "Ви перший користувач — код запрошення не потрібен."
        case nil:
            return "Перший користувач лишає поле порожнім. Наступні вводять код від адміністратора."
        }
    }

    private var actionTitle: String {
        switch tab {
        case .register:
            return householdHasAdmin == true ? "Приєднатися" : "Створити дім"
        case .login:
            return ConnectTab.login.actionTitle
        case .pair:
            return ConnectTab.pair.actionTitle
        }
    }

    private func refreshHousehold() async {
        let host = await client.firstReachableHost(session.candidateURLs())
        guard let host else {
            householdHasAdmin = nil
            return
        }
        do {
            let meta = try await client.meta(baseURL: host)
            if let hasAdmin = meta.hasAdmin {
                householdHasAdmin = hasAdmin
            } else if let setupRequired = meta.setupRequired {
                householdHasAdmin = !setupRequired
            } else {
                householdHasAdmin = nil
            }
        } catch {
            householdHasAdmin = nil
        }
    }

    private func submit() {
        busy = true
        session.saveHosts()
        session.lastError = nil
        Task {
            defer { busy = false }
            do {
                if tab == .register, householdHasAdmin == true {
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
        case .register: return "Створити дім"
        case .login: return "Увійти"
        case .pair: return "Привʼязати пристрій"
        }
    }
}
