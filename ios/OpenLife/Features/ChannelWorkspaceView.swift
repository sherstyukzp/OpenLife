import SwiftUI

struct ChannelWorkspaceView: View {
    var channel: LocalChannel
    var onOpenDrawer: () -> Void
    @State private var draft = ""
    @State private var messages: [String] = []

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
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
                            ForEach(Array(messages.enumerated()), id: \.offset) { _, text in
                                HStack {
                                    Spacer(minLength: 48)
                                    Text(text)
                                        .padding(12)
                                        .background(
                                            RoundedRectangle(cornerRadius: 16, style: .continuous)
                                                .fill(Color.white.opacity(0.12))
                                        )
                                }
                                .padding(.horizontal)
                            }
                        }
                    }
                    .frame(maxWidth: .infinity)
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
        }
        .preferredColorScheme(.dark)
    }

    private var emptyDescription: String {
        if channel.isInbox {
            return "Це ваш основний чат. Напишіть повідомлення — воно лишається на пристрої."
        }
        return "Це канал. Напишіть перше повідомлення — воно лишається на пристрої."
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
            Button(action: send) {
                Image(systemName: "arrow.up.circle.fill")
                    .font(.system(size: 32))
                    .foregroundStyle(draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? .gray : Color.white)
            }
            .disabled(draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            .accessibilityIdentifier("sendChannelMessage")
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 10)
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

    private func send() {
        let text = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return }
        messages.append(text)
        draft = ""
    }
}
