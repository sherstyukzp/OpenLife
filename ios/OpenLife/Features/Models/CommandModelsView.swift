import SwiftUI

struct CommandModelsView: View {
    @Bindable var session: SessionStore
    @Bindable var sync: SyncEngine
    @Bindable private var models = ModelStore.shared

    @State private var showAuthAlert = false
    @State private var showConnect = false

    private let placeholderLevels = [2, 3]

    var body: some View {
        Form {
            commandSection(level: 1, title: "LIGHT")
            ForEach(placeholderLevels, id: \.self) { level in
                placeholderSection(level: level)
            }

            if let message = models.lastMessage {
                Text(message).font(.footnote).foregroundStyle(.secondary)
            }
        }
        .navigationTitle("Командні моделі")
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

    @ViewBuilder
    private func commandSection(level: Int, title: String) -> some View {
        let release = models.latestReleases(kind: "command").first { ($0.level ?? 1) == level }
        Section(title) {
            if let release {
                let active = isActiveRelease(release)
                ForEach([release], id: \.rowID) { item in
                    ModelReleaseRow(
                        title: item.version.isEmpty ? item.commandLevelTitle : item.version,
                        release: item,
                        models: models,
                        installed: models.installed(for: item) != nil,
                        isActive: active,
                        onDownload: { attemptDownload(item) },
                        onDelete: { models.delete(release: item) }
                    )
                    if models.installed(for: item) != nil, !active, !models.needsDownload(item) {
                        Button("Використати") {
                            Task {
                                await NluEngine.shared.invalidate()
                                await NluEngine.shared.refreshRuntime()
                            }
                        }
                    }
                }
                .onDelete { _ in
                    models.delete(release: release)
                }
            } else if level == 1 {
                Text("Командні пакети NLU ще не опубліковані на сервері.")
                    .foregroundStyle(.secondary)
            }
        }
    }

    private func placeholderSection(level: Int) -> some View {
        let title = ModelRelease.placeholderCommand(level: level).commandLevelTitle.uppercased()
        return Section(title) {
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Text(ModelRelease.placeholderCommand(level: level).commandLevelTitle)
                        .foregroundStyle(.secondary)
                    Text("Незабаром")
                        .font(.caption)
                        .foregroundStyle(.tertiary)
                }
                Spacer()
            }
            .accessibilityElement(children: .combine)
        }
    }

    private func isActiveRelease(_ release: ModelRelease) -> Bool {
        guard let pack = CommandPackLocator.findLatest(
            root: FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
                .appendingPathComponent("OpenLife/Models", isDirectory: true)
        ) else { return false }
        return pack.version == release.version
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