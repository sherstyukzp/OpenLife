import SwiftUI

struct VoiceModelsView: View {
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine
    @Bindable private var models = ModelStore.shared

    var body: some View {
        Form {
            if voiceModels.isEmpty {
                Text("Голосові моделі ще не завантажені")
                    .foregroundStyle(.secondary)
            } else {
                ForEach(voiceModels) { item in
                    LabeledContent(item.version) {
                        Text(item.kind).font(.caption.monospaced())
                    }
                }
            }
            if let message = models.lastMessage {
                Text(message).font(.footnote).foregroundStyle(.secondary)
            }
            Section {
                Button(models.isPulling ? "Завантаження…" : "Оновити з сервера") {
                    Task { await models.pull(baseURL: sync.lastHost, token: session.accessToken) }
                }
                .disabled(models.isPulling)
            }
        }
        .navigationTitle("Голосові моделі")
        .onAppear { models.reloadInstalled() }
    }

    private var voiceModels: [ModelStore.InstalledModel] {
        models.installed.filter { $0.kind == "voice" }
    }
}