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
                Section {
                    ForEach(voiceModels) { item in
                        modelRow(item)
                    }
                    .onDelete(perform: deleteVoiceModels)
                }
            }
            if models.updateAvailable(for: "voice") {
                Label("На сервері є новіша версія", systemImage: "arrow.down.circle.fill")
                    .font(.footnote)
                    .foregroundStyle(.orange)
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
        .task {
            await models.refreshRemoteCatalog(baseURL: sync.lastHost, token: session.accessToken)
        }
    }

    private var voiceModels: [ModelStore.InstalledModel] {
        models.installed.filter { $0.kind == "voice" }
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

    private func deleteVoiceModels(at offsets: IndexSet) {
        for index in offsets {
            models.deleteInstalled(voiceModels[index])
        }
    }
}