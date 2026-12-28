import SwiftUI

struct RootView: View {
    @Bindable var session: SessionStore
    @Bindable var store: LocalStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var sync: SyncEngine

    var body: some View {
        if session.hasEnteredApp {
            TabView {
                TaskListView(store: store, session: session, sync: sync)
                    .tabItem { Label("Задачі", systemImage: "checklist") }
                SettingsView(session: session, llm: llm, sync: sync, store: store)
                    .tabItem { Label("Налаштування", systemImage: "gear") }
            }
        } else {
            ConnectView(session: session, onConnected: {})
        }
    }
}
