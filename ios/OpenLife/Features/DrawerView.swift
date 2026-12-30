import SwiftUI

struct DrawerView: View {
    @Bindable var store: LocalStore
    var hostReachable: Bool
    var selection: WorkspaceID
    var onSelect: (WorkspaceID) -> Void
    var onNewChannel: (String?) -> Void
    var onEditChannel: (LocalChannel) -> Void
    var onDeleteChannel: (LocalChannel) -> Void
    var onDeleteFolder: (LocalFolder) -> Void
    var onSettings: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            header
            Divider().overlay(DrawerPalette.hairline)
                .padding(.horizontal, 20)
                .padding(.bottom, 14)

            ScrollView {
                VStack(alignment: .leading, spacing: 6) {
                    inboxRow
                    ForEach(store.folders) { folder in
                        folderBlock(folder)
                    }
                    ForEach(store.unfiledChannels()) { channel in
                        channelRow(channel, showElbow: false)
                    }
                }
                .padding(.horizontal, 12)
            }

            newChannelButton
                .padding(.horizontal, 20)
                .padding(.top, 8)
                .padding(.bottom, 20)
        }
        .frame(maxHeight: .infinity, alignment: .top)
        .background(DrawerPalette.background.ignoresSafeArea())
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("drawer")
    }

    private var header: some View {
        HStack(spacing: 12) {
            OpenLifeMark()
                .frame(width: 34, height: 34)
            VStack(alignment: .leading, spacing: 2) {
                Text("OpenLife")
                    .font(.title3.weight(.semibold))
                    .foregroundStyle(.primary)
                HStack(spacing: 6) {
                    Circle()
                        .fill(hostReachable ? Color.green : Color.orange)
                        .frame(width: 7, height: 7)
                    Text(hostReachable ? "Хост" : "Офлайн")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(DrawerPalette.secondary)
                }
            }
            Spacer()
            Button(action: onSettings) {
                Image(systemName: "gearshape")
                    .font(.body.weight(.semibold))
                    .foregroundStyle(DrawerPalette.secondary)
            }
            .accessibilityIdentifier("openSettings")
            .accessibilityLabel("Налаштування")
        }
        .padding(.horizontal, 20)
        .padding(.top, 18)
        .padding(.bottom, 14)
    }

    private var inboxRow: some View {
        let selected = selection == .inbox
        return Button {
            onSelect(.inbox)
        } label: {
            HStack(spacing: 12) {
                channelGlyph(tint: .orange, symbol: .stack)
                VStack(alignment: .leading, spacing: 2) {
                    Text(InboxChannel.name)
                        .font(.body.weight(.semibold))
                        .foregroundStyle(.primary)
                    Text(InboxChannel.summary)
                        .font(.caption)
                        .foregroundStyle(DrawerPalette.secondary)
                }
                Spacer()
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 10)
            .background(
                RoundedRectangle(cornerRadius: 14, style: .continuous)
                    .fill(selected ? DrawerPalette.selected : Color.clear)
            )
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("inboxChannel")
        .accessibilityLabel(InboxChannel.name)
    }

    @ViewBuilder
    private func folderBlock(_ folder: LocalFolder) -> some View {
        let children = store.channels(in: folder.clientId)
        VStack(alignment: .leading, spacing: 2) {
            HStack(spacing: 8) {
                Button {
                    try? store.setFolderExpanded(clientId: folder.clientId, isExpanded: !folder.isExpanded)
                } label: {
                    HStack(spacing: 8) {
                        Image(systemName: "folder")
                            .font(.body)
                            .foregroundStyle(.primary)
                        Text(folder.name)
                            .font(.body.weight(.medium))
                            .foregroundStyle(.primary)
                        if folder.isExpanded {
                            Image(systemName: "chevron.down")
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(DrawerPalette.secondary)
                        } else {
                            Text(">")
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(DrawerPalette.secondary)
                            Text("\(children.count)")
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(DrawerPalette.secondary)
                        }
                        Spacer()
                    }
                }
                .buttonStyle(.plain)
                .accessibilityIdentifier("folder-\(folder.name)")

                Button {
                    onNewChannel(folder.clientId)
                } label: {
                    Image(systemName: "plus")
                        .font(.body.weight(.medium))
                        .foregroundStyle(.primary)
                        .frame(width: 28, height: 28)
                }
                .accessibilityLabel("Новий канал у теці \(folder.name)")
                .accessibilityIdentifier("addChannel-\(folder.name)")

                Menu {
                    Button("Видалити", role: .destructive) { onDeleteFolder(folder) }
                } label: {
                    Image(systemName: "ellipsis")
                        .font(.body.weight(.semibold))
                        .foregroundStyle(DrawerPalette.secondary)
                        .frame(width: 32, height: 32)
                        .contentShape(Rectangle())
                }
                .accessibilityIdentifier("folderMenu-\(folder.name)")
                .accessibilityLabel("Дії з текою \(folder.name)")
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 10)
            .contextMenu {
                Button("Видалити", role: .destructive) { onDeleteFolder(folder) }
            }

            if folder.isExpanded {
                ForEach(children) { channel in
                    channelRow(channel, showElbow: true)
                }
            }
        }
        .padding(.top, 8)
    }

    private func channelRow(_ channel: LocalChannel, showElbow: Bool) -> some View {
        let selected = selection == .channel(channel.clientId)
        return HStack(spacing: 4) {
            Button {
                onSelect(.channel(channel.clientId))
            } label: {
                HStack(spacing: 4) {
                    if showElbow {
                        ElbowGlyph()
                    }
                    HStack(spacing: 10) {
                        channelGlyph(tint: channel.tint, symbol: channel.symbol)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(channel.name)
                                .font(.body.weight(.medium))
                                .foregroundStyle(.primary)
                                .lineLimit(1)
                            if let summary = channel.summary, !summary.isEmpty {
                                Text(summary)
                                    .font(.caption)
                                    .foregroundStyle(DrawerPalette.secondary)
                                    .lineLimit(1)
                            }
                        }
                        Spacer(minLength: 0)
                    }
                    .padding(.horizontal, 8)
                    .padding(.vertical, 8)
                    .background(
                        RoundedRectangle(cornerRadius: 12, style: .continuous)
                            .fill(selected ? DrawerPalette.selected : Color.clear)
                    )
                }
            }
            .buttonStyle(.plain)
            .accessibilityIdentifier("channel-\(channel.name)")

            Menu {
                Button("Редагувати") { onEditChannel(channel) }
                Button("Видалити", role: .destructive) { onDeleteChannel(channel) }
            } label: {
                Image(systemName: "ellipsis")
                    .font(.body.weight(.semibold))
                    .foregroundStyle(DrawerPalette.secondary)
                    .frame(width: 32, height: 32)
                    .contentShape(Rectangle())
            }
            .accessibilityIdentifier("channelMenu-\(channel.name)")
            .accessibilityLabel("Дії з каналом \(channel.name)")
        }
        .contextMenu {
            Button("Редагувати") { onEditChannel(channel) }
            Button("Видалити", role: .destructive) { onDeleteChannel(channel) }
        }
    }

    private var newChannelButton: some View {
        Button {
            onNewChannel(nil)
        } label: {
            HStack(spacing: 10) {
                Image(systemName: "plus")
                    .font(.body.weight(.semibold))
                Text("Новий канал")
                    .font(.body.weight(.semibold))
                Spacer()
            }
            .foregroundStyle(.primary)
            .padding(.vertical, 8)
        }
        .accessibilityIdentifier("newChannel")
    }

    private func channelGlyph(tint: ChannelTint, symbol: ChannelSymbol) -> some View {
        Image(systemName: symbol.systemImage)
            .font(.system(size: 16, weight: .semibold))
            .foregroundStyle(tint.color)
            .frame(width: 28, height: 28)
    }
}

struct OpenLifeMark: View {
    var body: some View {
        ZStack {
            Circle()
                .fill(Color(red: 1.0, green: 0.55, blue: 0.38))
            Image(systemName: "leaf.fill")
                .font(.system(size: 15, weight: .bold))
                .foregroundStyle(.primary)
                .offset(x: 0.5, y: 0.5)
        }
        .accessibilityHidden(true)
    }
}

private struct ElbowGlyph: View {
    var body: some View {
        Path { path in
            path.move(to: CGPoint(x: 12, y: 0))
            path.addLine(to: CGPoint(x: 12, y: 16))
            path.addQuadCurve(to: CGPoint(x: 24, y: 26), control: CGPoint(x: 12, y: 26))
        }
        .stroke(DrawerPalette.elbow, style: StrokeStyle(lineWidth: 1.5, lineCap: .round))
        .frame(width: 26, height: 40)
        .accessibilityHidden(true)
    }
}

enum DrawerPalette {
    static let background = Color(.systemBackground)
    static let selected = Color.primary.opacity(0.08)
    static let secondary = Color.secondary
    static let hairline = Color.primary.opacity(0.12)
    static let elbow = Color.secondary.opacity(0.5)
}

extension ChannelTint {
    var color: Color {
        switch self {
        case .green: return Color(red: 0.32, green: 0.82, blue: 0.48)
        case .purple: return Color(red: 0.62, green: 0.48, blue: 0.98)
        case .pink: return Color(red: 0.95, green: 0.42, blue: 0.72)
        case .teal: return Color(red: 0.28, green: 0.78, blue: 0.78)
        case .orange: return Color(red: 1.0, green: 0.55, blue: 0.38)
        case .blue: return Color(red: 0.38, green: 0.62, blue: 0.98)
        }
    }
}
