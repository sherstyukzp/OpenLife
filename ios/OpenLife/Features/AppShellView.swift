import SwiftUI

struct AppShellView: View {
    @Bindable var session: SessionStore
    @Bindable var store: LocalStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var sync: SyncEngine

    @State private var drawerOpen = false
    @State private var selection: WorkspaceID = .inbox
    @State private var showingSettings = false
    @State private var showingNewChannel = false
    @State private var newChannelFolderId: String?

    var body: some View {
        GeometryReader { geo in
            let drawerWidth = min(340, geo.size.width * 0.86)
            ZStack(alignment: .leading) {
                workspace
                    .frame(width: geo.size.width, height: geo.size.height)

                if drawerOpen {
                    Color.black.opacity(0.38)
                        .ignoresSafeArea()
                        .onTapGesture { drawerOpen = false }
                        .accessibilityIdentifier("drawerScrim")

                    DrawerView(
                        store: store,
                        hostReachable: sync.hostReachable,
                        selection: selection,
                        onSelect: selectWorkspace,
                        onNewChannel: openNewChannel,
                        onSettings: {
                            drawerOpen = false
                            showingSettings = true
                        }
                    )
                    .frame(width: drawerWidth)
                    .frame(maxHeight: .infinity)
                    .ignoresSafeArea(edges: .bottom)
                    .transition(.move(edge: .leading))
                    .zIndex(1)
                }
            }
            .animation(.easeOut(duration: 0.22), value: drawerOpen)
        }
        .preferredColorScheme(.dark)
        .sheet(isPresented: $showingSettings) {
            SettingsView(session: session, llm: llm, sync: sync, store: store)
        }
        .sheet(isPresented: $showingNewChannel) {
            NewChannelSheet(store: store, presetFolderId: newChannelFolderId) { channel in
                selection = .channel(channel.clientId)
                drawerOpen = false
            }
        }
        .onAppear {
            if ProcessInfo.processInfo.arguments.contains("--ui-testing-open-drawer") {
                drawerOpen = true
            }
        }
        .task {
            await sync.probe(session: session)
        }
    }

    @ViewBuilder
    private var workspace: some View {
        switch selection {
        case .inbox:
            TaskListView(
                store: store,
                session: session,
                sync: sync,
                title: InboxChannel.name,
                onOpenDrawer: { drawerOpen = true }
            )
        case .channel(let id):
            if let channel = store.channel(clientId: id) {
                ChannelWorkspaceView(channel: channel, onOpenDrawer: { drawerOpen = true })
            } else {
                TaskListView(
                    store: store,
                    session: session,
                    sync: sync,
                    title: InboxChannel.name,
                    onOpenDrawer: { drawerOpen = true }
                )
            }
        }
    }

    private func selectWorkspace(_ id: WorkspaceID) {
        selection = id
        drawerOpen = false
    }

    private func openNewChannel(folderId: String?) {
        newChannelFolderId = folderId
        showingNewChannel = true
    }
}
