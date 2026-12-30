import SwiftUI

struct VoiceModelsView: View {
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine
    @Bindable private var models = ModelStore.shared

    @State private var showAuthAlert = false
    @State private var showConnect = false

    var body: some View {
        Form {
            let releases = models.latestReleases(kind: "voice")
            if releases.isEmpty {
                Text(emptyCopy)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(releases, id: \.rowID) { release in
                    Section {
                        ModelReleaseRow(
                            title: release.voiceDisplayTitle,
                            release: release,
                            models: models,
                            installed: models.installed(for: release) != nil,
                            isActive: false,
                            onDownload: { attemptDownload(release) },
                            onDelete: { models.delete(release: release) }
                        )
                    }
                }
                .onDelete { indexSet in
                    for index in indexSet {
                        models.delete(release: releases[index])
                    }
                }
            }

            if let message = models.lastMessage {
                Text(message).font(.footnote).foregroundStyle(.secondary)
            }

            Section {
                Text("Свайп вліво — видалити локальну копію. Завантаження з домашнього сервера після входу.")
            }
        }
        .navigationTitle("Голосові моделі")
        .onAppear { models.reloadInstalled() }
        .task {
            await models.refreshRemoteCatalog(baseURL: sync.lastHost, token: session.accessToken)
        }
        .refreshable {
            await models.refreshRemoteCatalog(baseURL: sync.lastHost, token: session.accessToken)
        }
        .modifier(ModelAuthAlertModifier(isPresented: $showAuthAlert, onSignIn: { showConnect = true }))
        .sheet(isPresented: $showConnect) {
            AuthSheetView(session: session, mode: .login, onSuccess: { showConnect = false })
        }
    }

    private var emptyCopy: String {
        if session.accessToken == nil {
            return "Увійдіть, щоб побачити каталог голосових моделей на сервері."
        }
        return "Голосових моделей ще немає на сервері або ви ще не завантажили жодної."
    }

    private func attemptDownload(_ release: ModelRelease) {
        guard session.accessToken != nil else {
            showAuthAlert = true
            return
        }
        Task {
            await models.download(release: release, baseURL: sync.lastHost, token: session.accessToken)
        }
    }
}