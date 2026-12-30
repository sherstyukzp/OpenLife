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
                ForEach(commandModels) { item in
                    LabeledContent(item.version) {
                        Text(item.kind).font(.caption.monospaced())
                    }
                }
            }
            LabeledContent("Стан NLU") {
                Text(nluRuntimeStatus)
                    .font(.caption)
                    .multilineTextAlignment(.trailing)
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
    }

    private var commandModels: [ModelStore.InstalledModel] {
        models.installed.filter { $0.kind == "command" }
    }

    private func refreshNlu() async {
        await NluEngine.shared.refreshRuntime()
        nluRuntimeStatus = NluEngine.shared.runtimeStatus
    }
}