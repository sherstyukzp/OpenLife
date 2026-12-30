import SwiftUI

struct CommandModelsView: View {
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine
    @Bindable private var models = ModelStore.shared

    @State private var nluRuntimeStatus = NluEngine.shared.runtimeStatus

    var body: some View {
        Form {
            if commandModels.isEmpty {
                Text("Командні пакети NLU ще не завантажені")
                    .foregroundStyle(.secondary)
            } else {
                Section {
                    ForEach(commandModels) { item in
                        modelRow(item)
                    }
                    .onDelete(perform: deleteCommandModels)
                }
            }
            LabeledContent("Стан NLU") {
                Text(nluRuntimeStatus)
                    .font(.caption)
                    .multilineTextAlignment(.trailing)
            }
            if models.updateAvailable(for: "command") {
                Label("На сервері є новіша версія", systemImage: "arrow.down.circle.fill")
                    .font(.footnote)
                    .foregroundStyle(.orange)
            }
            if let message = models.lastMessage {
                Text(message).font(.footnote).foregroundStyle(.secondary)
            }
            Section {
                Button(models.isPulling ? "Завантаження…" : "Оновити з сервера") {
                    Task {
                        await models.pull(baseURL: sync.lastHost, token: session.accessToken)
                        await refreshNlu()
                    }
                }
                .disabled(models.isPulling)
            }
        }
        .navigationTitle("Командні моделі")
        .onAppear {
            models.reloadInstalled()
            Task { await refreshNlu() }
        }
        .task {
            await models.refreshRemoteCatalog(baseURL: sync.lastHost, token: session.accessToken)
        }
    }

    private var commandModels: [ModelStore.InstalledModel] {
        models.installed.filter { $0.kind == "command" }
    }

    private func modelRow(_ item: ModelStore.InstalledModel) -> some View {
        LabeledContent {
            Text(item.kind).font(.caption.monospaced())
        } label: {
            HStack(spacing: 6) {
                Text(item.version)
                if models.updateAvailable(for: item.kind) {
                    Image(systemName: "circle.fill")
                        .font(.system(size: 8))
                        .foregroundStyle(.orange)
                        .accessibilityLabel("Доступне оновлення")
                }
            }
        }
    }

    private func deleteCommandModels(at offsets: IndexSet) {
        for index in offsets {
            models.deleteInstalled(commandModels[index])
        }
    }

    private func refreshNlu() async {
        await NluEngine.shared.refreshRuntime()
        nluRuntimeStatus = NluEngine.shared.runtimeStatus
    }
}