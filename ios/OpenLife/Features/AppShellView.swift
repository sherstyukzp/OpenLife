import SwiftUI

struct AppShellView: View {
    @Bindable var session: SessionStore
    @Bindable var store: LocalStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var sync: SyncEngine
    @Bindable var developerMode: DeveloperModeStore
    @Bindable var mcp: MCPSettingsStore

    @State private var drawerOpen = false
    @State private var selection: WorkspaceID = .inbox
    @State private var showingSettings = false
    @State private var showingNewChannel = false
    @State private var newChannelFolderId: String?
    @State private var editingChannel: LocalChannel?
    @State private var channelPendingDelete: LocalChannel?
    @State private var folderPendingDelete: LocalFolder?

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
                        onEditChannel: openEditChannel,
                        onDeleteChannel: { channel in
                            channelPendingDelete = channel
                        },
                        onDeleteFolder: { folder in
                            folderPendingDelete = folder
                        },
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
        .sheet(isPresented: $showingSettings) {
            SettingsView(
                session: session,
                llm: llm,
                sync: sync,
                developerMode: developerMode,
                mcp: mcp
            )
        }
        .sheet(isPresented: $showingNewChannel) {
            ChannelEditorSheet(store: store, presetFolderId: newChannelFolderId) { channel in
                selection = .channel(channel.clientId)
                drawerOpen = false
            }
        }
        .sheet(item: $editingChannel) { channel in
            ChannelEditorSheet(
                store: store,
                existing: channel,
                onSaved: { updated in
                    selection = .channel(updated.clientId)
                    drawerOpen = false
                },
                onDeleted: {
                    if selection == .channel(channel.clientId) {
                        selection = .inbox
                    }
                    drawerOpen = false
                }
            )
        }
        .confirmationDialog(
            deleteDialogTitle,
            isPresented: Binding(
                get: { channelPendingDelete != nil },
                set: { if !$0 { channelPendingDelete = nil } }
            ),
            titleVisibility: .visible
        ) {
            Button("Видалити", role: .destructive) {
                if let channel = channelPendingDelete {
                    deleteChannel(channel)
                }
            }
            Button("Скасувати", role: .cancel) {
                channelPendingDelete = nil
            }
        } message: {
            Text("Канал зникне з цього пристрою.")
        }
        .confirmationDialog(
            deleteFolderDialogTitle,
            isPresented: Binding(
                get: { folderPendingDelete != nil },
                set: { if !$0 { folderPendingDelete = nil } }
            ),
            titleVisibility: .visible
        ) {
            Button("Видалити", role: .destructive) {
                if let folder = folderPendingDelete {
                    deleteFolder(folder)
                }
            }
            Button("Скасувати", role: .cancel) {
                folderPendingDelete = nil
            }
        } message: {
            Text("Тека зникне. Канали з неї залишаться без теки.")
        }
        .onAppear(perform: applyLaunchArguments)
        .task {
            await sync.probe(session: session)
        }
        .task(id: session.isPaired) {
            guard session.isPaired else { return }
            await sync.syncNow(store: store, session: session)
        }
    }

    private var deleteDialogTitle: String {
        if let name = channelPendingDelete?.name {
            return "Видалити канал «\(name)»?"
        }
        return "Видалити канал?"
    }

    private var deleteFolderDialogTitle: String {
        if let name = folderPendingDelete?.name {
            return "Видалити теку «\(name)»?"
        }
        return "Видалити теку?"
    }

    @ViewBuilder
    private var workspace: some View {
        if let channel = activeChannel {
            ChannelWorkspaceView(
                channel: channel,
                onOpenDrawer: { drawerOpen = true },
                onChannelDeleted: { selection = .inbox },
                store: store,
                llm: llm,
                session: session,
                sync: sync,
                developerMode: developerMode
            )
        } else {
            ChannelWorkspaceView(
                channel: fallbackInbox,
                onOpenDrawer: { drawerOpen = true },
                onChannelDeleted: { selection = .inbox },
                store: store,
                llm: llm,
                session: session,
                sync: sync,
                developerMode: developerMode
            )
        }
    }

    private var activeChannel: LocalChannel? {
        switch selection {
        case .inbox:
            return store.inbox
        case .channel(let id):
            return store.channel(clientId: id) ?? store.inbox
        }
    }

    private var fallbackInbox: LocalChannel {
        LocalChannel(
            clientId: InboxChannel.clientId,
            name: InboxChannel.name,
            summary: InboxChannel.summary,
            tint: .orange,
            symbol: .stack,
            folderClientId: nil,
            isInbox: true,
            sortOrder: 0
        )
    }

    private func selectWorkspace(_ id: WorkspaceID) {
        selection = id
        drawerOpen = false
    }

    private func openNewChannel(folderId: String?) {
        newChannelFolderId = folderId
        showingNewChannel = true
    }

    private func openEditChannel(_ channel: LocalChannel) {
        editingChannel = channel
        drawerOpen = false
    }

    private func deleteChannel(_ channel: LocalChannel) {
        do {
            try store.deleteChannel(clientId: channel.clientId)
            if selection == .channel(channel.clientId) {
                selection = .inbox
            }
        } catch {
            session.lastError = error.localizedDescription
        }
        channelPendingDelete = nil
    }

    private func deleteFolder(_ folder: LocalFolder) {
        do {
            try store.deleteFolder(clientId: folder.clientId)
        } catch {
            session.lastError = error.localizedDescription
        }
        folderPendingDelete = nil
    }

    private func applyLaunchArguments() {
        let args = ProcessInfo.processInfo.arguments
        if args.contains("--ui-testing-open-drawer") {
            drawerOpen = true
        }
        if args.contains("--ui-testing-open-settings") {
            drawerOpen = false
            showingSettings = true
        }
        if args.contains("--ui-testing-edit-channel") {
            if let channel = store.channels.first(where: { $0.name == "tacticmap-ua" && !$0.isInbox }) {
                editingChannel = channel
                drawerOpen = false
            }
        }
    }
}
