import SwiftUI

struct RootView: View {
    @Bindable var session: SessionStore
    @Bindable var store: LocalStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var sync: SyncEngine

    var body: some View {
        if session.hasEnteredApp {
            AppShellView(session: session, store: store, llm: llm, sync: sync)
        } else {
            ConnectView(session: session, onConnected: {})
        }
    }
}
