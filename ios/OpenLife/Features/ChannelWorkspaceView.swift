import SwiftUI

struct ChannelWorkspaceView: View {
    var channel: LocalChannel
    var onOpenDrawer: () -> Void
    @Bindable var store: LocalStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine
    @Bindable var developerMode: DeveloperModeStore

    @State private var draft = ""
    @State private var messages: [LocalMessage] = []
    @State private var sending = false
    @State private var engine = ChatEngine(nlu: NluEngine.shared)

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
            .background(Color(.systemBackground))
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
        .id(channel.clientId)
        .alert(
            "Чи була відповідь правильною?",
            isPresented: developerFeedbackBinding,
            presenting: developerMode.pendingReview
        ) { _ in
            Button("Так") { developerMode.submitReview(correct: true) }
            Button("Ні") { developerMode.submitReview(correct: false) }
            Button("Пропустити", role: .cancel) { developerMode.dismissReview() }
        } message: { prompt in
            Text(prompt.assistantText)
        }
    }

    private var developerFeedbackBinding: Binding<Bool> {
        Binding(
            get: { developerMode.pendingReview != nil },
            set: { if !$0 { developerMode.dismissReview() } }
        )
    }

    private var emptyDescription: String {
        if channel.isInbox {
            return "Це ваш основний чат з AI. Напишіть повідомлення — CRUD сутностей іде звідси."
        }
        return "Це канал. Повідомлення лишаються в ньому. CRUD — з розмови."
    }

    private func bubbleBackground(isUser: Bool) -> some View {
        RoundedRectangle(cornerRadius: 18, style: .continuous)
            .fill(isUser ? Color.accentColor : Color(.systemBackground))
            .shadow(color: Color.black.opacity(isUser ? 0.08 : 0.12), radius: 2, y: 1)
    }

    private func messageBubble(_ message: LocalMessage) -> some View {
        let isUser = message.role == .user
        return HStack {
            if isUser { Spacer(minLength: 48) }
            Text(ChatMessageDisplay.visibleText(message.content, showWireFormat: developerMode.isEnabled))
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
                .background(bubbleBackground(isUser: isUser))
                .foregroundStyle(isUser ? Color.white : Color.primary)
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
                        .fill(Color(.secondarySystemGroupedBackground))
                )
                .overlay(
                    RoundedRectangle(cornerRadius: 22, style: .continuous)
                        .strokeBorder(Color(.separator).opacity(0.35), lineWidth: 1)
                )
                .accessibilityIdentifier("channelDraft")
                .accessibilityLabel("Повідомлення")
            Button(action: { Task { await send() } }) {
                Image(systemName: "arrow.up.circle.fill")
                    .font(.system(size: 32))
                    .foregroundStyle(canSend ? Color.accentColor : .secondary)
            }
            .disabled(!canSend)
            .accessibilityIdentifier("sendChannelMessage")
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 10)
        .background(Color(.systemGroupedBackground))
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
            let catalog = store.chatCatalog()
            let result = await engine.complete(
                userText: text,
                history: history,
                catalog: catalog,
                llm: llm.snapshot(),
                host: sync.lastHost,
                token: session.accessToken,
                apply: { action in try store.apply(action) }
            )
            _ = try store.appendMessage(
                channelClientId: channel.clientId,
                role: .assistant,
                content: result.reply
            )
            reload()
            let snapshot = llm.snapshot()
            developerMode.offerReview(
                userText: text,
                assistantText: result.reply,
                mode: snapshot.mode
            )
            await sync.syncNow(store: store, session: session)
        } catch {
            session.lastError = error.localizedDescription
        }
        sending = false
    }

}
