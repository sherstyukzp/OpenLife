import SwiftUI

struct ChannelEditorSheet: View {
    @Bindable var store: LocalStore
    var existing: LocalChannel?
    var presetFolderId: String?
    var onSaved: (LocalChannel) -> Void
    var onDeleted: (() -> Void)?
    var onHistoryCleared: (() -> Void)?
    var historyOnly = false

    @Environment(\.dismiss) private var dismiss
    @State private var name = ""
    @State private var summary = ""
    @State private var folderId: String?
    @State private var tint: ChannelTint = .green
    @State private var symbol: ChannelSymbol = .check
    @State private var showingNewFolder = false
    @State private var newFolderName = ""
    @State private var errorText: String?
    @State private var confirmDelete = false
    @State private var confirmClearHistory = false

    private var isEditing: Bool { existing != nil }

    var body: some View {
        NavigationStack {
            Form {
                if !historyOnly {
                    Section("Канал") {
                        TextField("Назва", text: $name)
                            .accessibilityIdentifier("channelName")
                        TextField("Опис", text: $summary)
                            .accessibilityIdentifier("channelSummary")
                    }
                    Section("Тека") {
                        Picker("Група", selection: $folderId) {
                            Text("Без теки").tag(Optional<String>.none)
                            ForEach(store.folders) { folder in
                                Text(folder.name).tag(Optional(folder.clientId))
                            }
                        }
                        .accessibilityIdentifier("channelFolder")
                        Button("Нова тека") {
                            showingNewFolder = true
                        }
                        .accessibilityIdentifier("newFolder")
                    }
                    Section("Вигляд") {
                        Picker("Колір", selection: $tint) {
                            ForEach(ChannelTint.allCases) { item in
                                Text(item.title).tag(item)
                            }
                        }
                        Picker("Іконка", selection: $symbol) {
                            ForEach(ChannelSymbol.channelCases) { item in
                                Label(item.title, systemImage: item.systemImage).tag(item)
                            }
                        }
                    }
                }
                if isEditing {
                    Section {
                        Button("Видалити історію", role: .destructive) {
                            confirmClearHistory = true
                        }
                        .accessibilityIdentifier("clearChannelHistory")
                        if !historyOnly {
                            Button("Видалити канал", role: .destructive) {
                                confirmDelete = true
                            }
                            .accessibilityIdentifier("deleteChannel")
                        }
                    }
                }
                if let errorText {
                    Section {
                        Text(errorText).foregroundStyle(.red)
                    }
                }
            }
            .navigationTitle(historyOnly ? "Історія" : (isEditing ? "Канал" : "Новий канал"))
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(historyOnly ? "Закрити" : "Скасувати") { dismiss() }
                }
                if !historyOnly {
                    ToolbarItem(placement: .confirmationAction) {
                        Button(isEditing ? "Зберегти" : "Створити") { save() }
                            .accessibilityIdentifier("saveChannel")
                    }
                }
            }
            .alert("Нова тека", isPresented: $showingNewFolder) {
                TextField("Назва теки", text: $newFolderName)
                Button("Скасувати", role: .cancel) {
                    newFolderName = ""
                }
                Button("Створити") { createFolder() }
            }
            .confirmationDialog(
                "Видалити канал «\(name)»?",
                isPresented: $confirmDelete,
                titleVisibility: .visible
            ) {
                Button("Видалити", role: .destructive) { deleteChannel() }
                Button("Скасувати", role: .cancel) {}
            } message: {
                Text("Канал зникне з цього пристрою.")
            }
            .confirmationDialog(
                "Видалити історію «\(name)»?",
                isPresented: $confirmClearHistory,
                titleVisibility: .visible
            ) {
                Button("Видалити історію", role: .destructive) { clearHistory() }
                Button("Скасувати", role: .cancel) {}
            } message: {
                Text("Повідомлення цього каналу зникнуть з цього пристрою.")
            }
            .onAppear(perform: hydrate)
        }
    }

    private func hydrate() {
        if let existing {
            name = existing.name
            summary = existing.summary ?? ""
            folderId = existing.folderClientId
            tint = existing.tint
            symbol = existing.symbol
        } else {
            folderId = presetFolderId
        }
    }

    private func save() {
        do {
            let channel: LocalChannel
            if let existing {
                channel = try store.updateChannel(
                    clientId: existing.clientId,
                    name: name,
                    summary: summary,
                    folderClientId: folderId,
                    tint: tint,
                    symbol: symbol
                )
            } else {
                channel = try store.createChannel(
                    name: name,
                    summary: summary,
                    folderClientId: folderId,
                    tint: tint,
                    symbol: symbol
                )
            }
            errorText = nil
            onSaved(channel)
            dismiss()
        } catch {
            errorText = error.localizedDescription
        }
    }

    private func deleteChannel() {
        guard let existing else { return }
        do {
            try store.deleteChannel(clientId: existing.clientId)
            errorText = nil
            onDeleted?()
            dismiss()
        } catch {
            errorText = error.localizedDescription
        }
    }

    private func clearHistory() {
        guard let existing else { return }
        do {
            try store.deleteMessages(in: existing.clientId)
            errorText = nil
            onHistoryCleared?()
            dismiss()
        } catch {
            errorText = error.localizedDescription
        }
    }

    private func createFolder() {
        do {
            let folder = try store.createFolder(name: newFolderName)
            folderId = folder.clientId
            newFolderName = ""
            errorText = nil
        } catch {
            errorText = error.localizedDescription
        }
    }
}

extension ChannelSymbol {
    static var channelCases: [ChannelSymbol] {
        allCases.filter { $0 != .folder && $0 != .stack }
    }

    var title: String {
        switch self {
        case .stack: return "Стос"
        case .check: return "Проєкт"
        case .globe: return "Світ"
        case .chat: return "Чат"
        case .heart: return "Серце"
        case .star: return "Зірка"
        case .bolt: return "Імпульс"
        case .folder: return "Тека"
        }
    }
}
