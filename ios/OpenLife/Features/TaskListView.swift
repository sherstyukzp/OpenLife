import SwiftUI

struct TaskListView: View {
    @Bindable var store: LocalStore
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine
    var title: String = InboxChannel.name
    var onOpenDrawer: () -> Void = {}
    @State private var draft = ""
    @State private var showingComposer = false
    @State private var errorText: String?

    var body: some View {
        NavigationStack {
            List {
                if let errorText {
                    Text(errorText).foregroundStyle(.red)
                }
                ForEach(store.tasks) { task in
                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            Text(task.title)
                                .strikethrough(task.completedAt != nil)
                            Spacer()
                            statusLabel(task.syncStatus)
                        }
                        if let notes = task.notes, !notes.isEmpty {
                            Text(notes).font(.footnote).foregroundStyle(.secondary)
                        }
                    }
                    .accessibilityIdentifier("task-\(task.title)")
                    .swipeActions {
                        Button("Готово") {
                            try? store.completeTask(clientId: task.clientId)
                        }
                        .tint(.green)
                    }
                }
                .onDelete { index in
                    for i in index {
                        try? store.deleteTask(clientId: store.tasks[i].clientId)
                    }
                }
            }
            .overlay {
                if store.tasks.isEmpty {
                    ContentUnavailableView(
                        "Немає задач",
                        systemImage: "checklist",
                        description: Text("Створіть задачу — вона залишиться на пристрої, навіть без мережі.")
                    )
                }
            }
            .scrollContentBackground(.hidden)
            .background(Color(red: 0.07, green: 0.07, blue: 0.07))
            .navigationTitle(title)
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    HStack(spacing: 10) {
                        Button(action: onOpenDrawer) {
                            Image(systemName: "line.3.horizontal")
                                .font(.body.weight(.semibold))
                        }
                        .accessibilityIdentifier("openDrawer")
                        .accessibilityLabel("Меню")
                        connectionChip
                    }
                }
                ToolbarItem(placement: .topBarTrailing) {
                    Button {
                        showingComposer = true
                    } label: {
                        Image(systemName: "plus")
                    }
                    .accessibilityIdentifier("addTask")
                    .accessibilityLabel("Додати задачу")
                }
            }
            .sheet(isPresented: $showingComposer) {
                NavigationStack {
                    Form {
                        TextField("Назва", text: $draft)
                            .accessibilityIdentifier("taskTitle")
                    }
                    .navigationTitle("Нова задача")
                    .toolbar {
                        ToolbarItem(placement: .cancellationAction) {
                            Button("Скасувати") { showingComposer = false }
                        }
                        ToolbarItem(placement: .confirmationAction) {
                            Button("Зберегти") { saveDraft() }
                                .accessibilityIdentifier("saveTask")
                        }
                    }
                }
                .presentationDetents([.medium])
            }
            .task {
                await sync.probe(session: session)
            }
        }
    }

    private var connectionChip: some View {
        HStack(spacing: 6) {
            Circle()
                .fill(sync.hostReachable ? Color.green : Color.orange)
                .frame(width: 8, height: 8)
            Text(sync.hostReachable ? "Хост" : "Офлайн")
                .font(.caption.weight(.semibold))
        }
        .accessibilityIdentifier(sync.hostReachable ? "hostOnline" : "hostOffline")
    }

    @ViewBuilder
    private func statusLabel(_ status: MutationSyncStatus) -> some View {
        switch status {
        case .pending:
            Text("Очікує синхронізації")
                .font(.caption)
                .foregroundStyle(.orange)
                .accessibilityIdentifier("pendingSync")
        case .conflicted:
            Text("Конфлікт")
                .font(.caption)
                .foregroundStyle(.red)
        case .synced:
            EmptyView()
        }
    }

    private func saveDraft() {
        do {
            _ = try store.createTask(title: draft)
            draft = ""
            showingComposer = false
            errorText = nil
        } catch {
            errorText = error.localizedDescription
        }
    }
}
