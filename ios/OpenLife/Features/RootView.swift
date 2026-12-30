import SwiftUI

struct RootView: View {
    @Bindable var session: SessionStore
    @Bindable var store: LocalStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var sync: SyncEngine
    @Bindable var developerMode: DeveloperModeStore
    @Bindable var mcp: MCPSettingsStore

    var body: some View {
        if session.hasEnteredApp {
            AppShellView(
                session: session,
                store: store,
                llm: llm,
                sync: sync,
                developerMode: developerMode,
                mcp: mcp
            )
        } else {
            WelcomeView(session: session, onConnected: {})
        }
    }
}
