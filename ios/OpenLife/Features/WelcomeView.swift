import SwiftUI

/// First launch: Вхід / Реєстрація; server pairing lives under the gear menu.
struct WelcomeView: View {
    @Bindable var session: SessionStore
    var onConnected: () -> Void

    @State private var authSheet: AuthSheetMode?
    @State private var showingServerSetup = false

    var body: some View {
        NavigationStack {
            VStack(spacing: 28) {
                Spacer()
                OpenLifeMark()
                    .frame(width: 72, height: 72)
                Text("OpenLife")
                    .font(.largeTitle.weight(.bold))
                VStack(spacing: 14) {
                    Button {
                        authSheet = .login
                    } label: {
                        Text("Вхід")
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.borderedProminent)
                    .accessibilityIdentifier("welcomeLogin")

                    Button {
                        authSheet = .register
                    } label: {
                        Text("Реєстрація")
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.bordered)
                    .accessibilityIdentifier("welcomeRegister")
                }
                .padding(.horizontal, 32)
                .frame(maxWidth: 420)

                if let error = session.lastError {
                    Text(error)
                        .font(.footnote)
                        .foregroundStyle(.red)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 24)
                }

                Spacer()

                Button("Працювати офлайн") {
                    session.enterOfflineMode()
                    onConnected()
                }
                .font(.subheadline)
                .accessibilityIdentifier("workOffline")
                .padding(.bottom, 24)
            }
            .navigationTitle("OpenLife")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button {
                        showingServerSetup = true
                    } label: {
                        Image(systemName: "gearshape")
                    }
                    .accessibilityIdentifier("welcomeServerSetup")
                    .accessibilityLabel("Налаштування сервера")
                }
            }
            .sheet(item: $authSheet) { mode in
                AuthSheetView(session: session, mode: mode, onSuccess: {
                    authSheet = nil
                    onConnected()
                })
            }
            .sheet(isPresented: $showingServerSetup) {
                ServerSetupSheet(session: session)
            }
        }
    }
}

enum AuthSheetMode: String, Identifiable {
    case login
    case register

    var id: String { rawValue }
}