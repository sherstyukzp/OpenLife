import SwiftUI

@main
struct OpenLifeApp: App {
    @State private var session = SessionStore()
    @State private var llm = LLMSettingsStore()
    @State private var sync = SyncEngine()
    @State private var developerMode = DeveloperModeStore()
    @State private var mcp = MCPSettingsStore()
    @State private var store: LocalStore = {
        do {
            if ProcessInfo.processInfo.arguments.contains("--ui-testing-offline") {
                let store = try LocalStore.inMemory()
                try store.seedDemoWorkspace()
                return store
            }
            return try LocalStore()
        } catch {
            preconditionFailure("Не вдалося відкрити локальний SQLite: \(error)")
        }
    }()

    var body: some Scene {
        WindowGroup {
            RootView(
                session: session,
                store: store,
                llm: llm,
                sync: sync,
                developerMode: developerMode,
                mcp: mcp
            )
                .onAppear {
                    AuthRefresh.store = session
                    applyLaunchArguments()
                }
        }
    }

    private func applyLaunchArguments() {
        let args = ProcessInfo.processInfo.arguments
        if args.contains("--ui-testing-offline") {
            session.enterOfflineMode()
        }
    }
}
