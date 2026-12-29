import SwiftUI

struct ChannelWorkspaceView: View {
    var channel: LocalChannel
    var onOpenDrawer: () -> Void
    @Bindable var store: LocalStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine

    @State private var draft = ""
    @State private var messages: [LocalMessage] = []
    @State private var sending = false
    @State private var engine = ChatEngine()

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                ScrollViewReader { proxy in
                    ScrollView {
                        VStack(alignment: .leading, spacing: 12) {
                            if let summary = channel.summary, !summary.isEmpty {
                                Text(summary)
                                    .font(.subheadline)
                                    .foregroundStyle(.secondary)
                                    .padding(.horizontal)
                                    .padding(.top, 8)
                            }
                            if messages.isEmpty {
                                ContentUnavailableView(
                                    channel.name,
                                    systemImage: channel.symbol.systemImage,
                                    description: Text(emptyDescription)
                                )
                                .foregroundStyle(.primary)
                            } else {
                                ForEach(messages) { message in
                                    messageBubble(message)
                                        .id(message.clientId)
                                }
                            }
                        }
                        .frame(maxWidth: .infinity)
                    }
                    .onChange(of: messages.count) { _, _ in
                        if let last = messages.last {
                            proxy.scrollTo(last.clientId, anchor: .bottom)
                        }
                    }
                }
                composer
            }
            .background(Color.black)
            .navigationTitle(channel.name)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    drawerButton
                }
            }
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier(channel.isInbox ? "inboxChat" : "channelChat")
            .onAppear(perform: reload)
            .onChange(of: channel.clientId) { _, _ in
                draft = ""
                reload()
            }
        }
        .preferredColorScheme(.dark)
        .id(channel.clientId)
    }

    private var emptyDescription: String {
        if channel.isInbox {
            return "Це ваш основний чат з AI. Напишіть повідомлення — CRUD сутностей іде звідси."
        }
        return "Це канал. Повідомлення лишаються в ньому. CRUD — з розмови."
    }

    private func messageBubble(_ message: LocalMessage) -> some View {
        let isUser = message.role == .user
        return HStack {
            if isUser { Spacer(minLength: 48) }
            Text(message.content)
                .padding(12)
                .background(
                    RoundedRectangle(cornerRadius: 16, style: .continuous)
                        .fill(isUser ? Color.white.opacity(0.12) : Color.white.opacity(0.06))
                )
                .accessibilityIdentifier(isUser ? "userMessage" : "assistantMessage")
            if !isUser { Spacer(minLength: 48) }
        }
        .padding(.horizontal)
    }

    private var composer: some View {
        HStack(spacing: 10) {
            TextField("Повідомлення", text: $draft, axis: .vertical)
                .textFieldStyle(.plain)
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
                .background(
                    RoundedRectangle(cornerRadius: 22, style: .continuous)
                        .fill(Color.white.opacity(0.08))
                )
                .accessibilityIdentifier("channelDraft")
                .accessibilityLabel("Повідомлення")
            Button(action: { Task { await send() } }) {
                Image(systemName: "arrow.up.circle.fill")
                    .font(.system(size: 32))
                    .foregroundStyle(canSend ? Color.white : .gray)
            }
            .disabled(!canSend)
            .accessibilityIdentifier("sendChannelMessage")
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 10)
    }

    private var canSend: Bool {
        !sending && !draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    private var drawerButton: some View {
        Button(action: onOpenDrawer) {
            Image(systemName: "line.3.horizontal")
                .font(.body.weight(.semibold))
                .foregroundStyle(.primary)
        }
        .accessibilityIdentifier("openDrawer")
        .accessibilityLabel("Меню")
    }

    private func reload() {
        messages = (try? store.messages(in: channel.clientId)) ?? []
    }

    @MainActor
    private func send() async {
        let text = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty, !sending else { return }
        sending = true
        draft = ""
        do {
            _ = try store.appendMessage(channelClientId: channel.clientId, role: .user, content: text)
            reload()
            let history = messages
            let tasks = store.tasks.map {
                ChatTaskRef(clientId: $0.clientId, title: $0.title, completed: $0.completedAt != nil)
            }
            let result = await engine.complete(
                userText: text,
                history: history,
                tasks: tasks,
                llm: llm.snapshot(),
                host: sync.lastHost,
                token: session.accessToken
            )
            try apply(result.actions, tasks: tasks)
            _ = try store.appendMessage(
                channelClientId: channel.clientId,
                role: .assistant,
                content: result.reply
            )
            reload()
            await sync.syncNow(store: store, session: session)
        } catch {
            session.lastError = error.localizedDescription
        }
        sending = false
    }

    private func apply(_ actions: [ChatAction], tasks: [ChatTaskRef]) throws {
        for action in actions {
            switch action {
            case .createTask(let title):
                _ = try store.createTask(title: title)
            case .completeTask(let query):
                if let match = ChatIntent.matchTask(query, in: tasks, preferOpen: true) {
                    try store.completeTask(clientId: match.clientId)
                }
            case .deleteTask(let query):
                if let match = ChatIntent.matchTask(query, in: tasks, preferOpen: false) {
                    try store.deleteTask(clientId: match.clientId)
                }
            case .listTasks:
                break
            }
        }
    }
}
