import SwiftUI

struct NewChannelSheet: View {
    @Bindable var store: LocalStore
    var presetFolderId: String?
    var onCreated: (LocalChannel) -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var name = ""
    @State private var summary = ""
    @State private var folderId: String?
    @State private var tint: ChannelTint = .green
    @State private var symbol: ChannelSymbol = .check
    @State private var showingNewFolder = false
    @State private var newFolderName = ""
    @State private var errorText: String?

    var body: some View {
        NavigationStack {
            Form {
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
                if let errorText {
                    Section {
                        Text(errorText).foregroundStyle(.red)
                    }
                }
            }
            .navigationTitle("Новий канал")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Скасувати") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Створити") { save() }
                        .accessibilityIdentifier("saveChannel")
                }
            }
            .alert("Нова тека", isPresented: $showingNewFolder) {
                TextField("Назва теки", text: $newFolderName)
                Button("Скасувати", role: .cancel) {
                    newFolderName = ""
                }
                Button("Створити") { createFolder() }
            }
            .onAppear {
                folderId = presetFolderId
            }
        }
        .preferredColorScheme(.dark)
    }

    private func save() {
        do {
            let channel = try store.createChannel(
                name: name,
                summary: summary,
                folderClientId: folderId,
                tint: tint,
                symbol: symbol
            )
            errorText = nil
            onCreated(channel)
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
