import SwiftUI

struct ChannelWorkspaceView: View {
    var channel: LocalChannel
    var onOpenDrawer: () -> Void
    var onChannelDeleted: () -> Void = {}
    @Bindable var store: LocalStore
    @Bindable var llm: LLMSettingsStore
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine
    @Bindable var developerMode: DeveloperModeStore

    @State private var draft = ""
    @State private var messages: [LocalMessage] = []
    @State private var sending = false
    @State private var engine = ChatEngine(nlu: NluEngine.shared)
    @State private var isDraftDictated = false
    @State private var showingProviders = false
    @State private var showingChannelActions = false
    @State private var isNearBottom = true
    @Bindable private var speech = SpeechStore.shared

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
                            Color.clear
                                .frame(height: 1)
                                .id("bottom")
                                .onAppear { isNearBottom = true }
                                .onDisappear { isNearBottom = false }
                        }
                        .frame(maxWidth: .infinity)
                    }
                    .scrollDismissesKeyboard(.interactively)
                    .overlay(alignment: .bottomTrailing) {
                        if !isNearBottom, !messages.isEmpty {
                            scrollToBottomButton {
                                scrollToBottom(proxy)
                            }
                        }
                    }
                    .onChange(of: messages.count) { _, _ in
                        scrollToBottom(proxy)
                    }
                    .onAppear {
                        scrollToBottom(proxy)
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
                ToolbarItem(placement: .principal) {
                    Button {
                        showingChannelActions = true
                    } label: {
                        Text(channel.name)
                            .font(.headline)
                            .foregroundStyle(.primary)
                    }
                    .accessibilityIdentifier("channelTitle")
                    .accessibilityLabel(channel.name)
                    .accessibilityHint("Редагувати канал або видалити історію")
                }
            }
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier(channel.isInbox ? "inboxChat" : "channelChat")
            .onAppear(perform: reload)
            .onChange(of: channel.clientId) { _, _ in
                draft = ""
                isNearBottom = true
                reload()
            }
        }
        .id(channel.clientId)
        .sheet(isPresented: $showingChannelActions) {
            ChannelEditorSheet(
                store: store,
                existing: channel,
                onSaved: { _ in },
                onDeleted: {
                    onChannelDeleted()
                },
                onHistoryCleared: reload,
                historyOnly: channel.isInbox
            )
        }
        .sheet(isPresented: $showingProviders) {
            NavigationStack {
                LLMProvidersView(llm: llm, session: session, sync: sync)
                    .toolbar {
                        ToolbarItem(placement: .cancellationAction) {
                            Button("Закрити") { showingProviders = false }
                        }
                    }
            }
        }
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
        VStack(spacing: 0) {
            ChatAssistantPicker(
                llm: llm,
                hostReachable: sync.hostReachable,
                isPaired: session.isPaired,
                onAddProvider: { showingProviders = true }
            )
            ChannelComposer(
                draft: $draft,
                sending: sending,
                onSend: { Task { await send() } },
                onDictated: { isDraftDictated = true }
            )
        }
        .onChange(of: draft) { _, text in
            if text.isEmpty { isDraftDictated = false }
        }
    }

    private func scrollToBottomButton(action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: "chevron.down")
                .font(.system(size: 18, weight: .semibold))
                .frame(width: 44, height: 44)
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .modifier(ScrollToBottomChrome())
        .accessibilityIdentifier("scrollChatToBottom")
        .accessibilityLabel("До останнього повідомлення")
        .padding(.trailing)
        .padding(.bottom, 8)
        .transition(.opacity)
    }

    private func scrollToBottom(_ proxy: ScrollViewProxy) {
        withAnimation { proxy.scrollTo("bottom", anchor: .bottom) }
        isNearBottom = true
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
        let dictated = isDraftDictated
        sending = true
        draft = ""
        isDraftDictated = false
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
                mode: snapshot.mode,
                nlu: result.nlu,
                commandModel: engine.nlu?.packVersion,
                isVoice: dictated
            )
            if dictated {
                speech.speakReply(ChatMessageDisplay.visibleText(result.reply, showWireFormat: false))
            }
            await sync.syncNow(store: store, session: session)
        } catch {
            session.lastError = error.localizedDescription
        }
        sending = false
    }

}

private struct ScrollToBottomChrome: ViewModifier {
    func body(content: Content) -> some View {
        if #available(iOS 26.0, *) {
            content.glassEffect(.regular.interactive(), in: .circle)
        } else {
            content
                .background(.ultraThinMaterial, in: Circle())
                .overlay(Circle().strokeBorder(Color.primary.opacity(0.08)))
        }
    }
}
