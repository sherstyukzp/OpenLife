import SwiftUI

struct ModelReleaseRow: View {
    let title: String
    let release: ModelRelease
    @Bindable var models: ModelStore
    let installed: Bool
    let isActive: Bool
    let onDownload: () -> Void
    let onDelete: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 6) {
                        Text(title)
                            .font(.headline)
                        if models.hasUpdate(release) {
                            Image(systemName: "circle.fill")
                                .font(.system(size: 8))
                                .foregroundStyle(.orange)
                                .accessibilityLabel("Доступне оновлення")
                        }
                    }
                    subtitle
                    if isActive {
                        Label("Використовується", systemImage: "checkmark.circle.fill")
                            .font(.caption)
                            .foregroundStyle(.green)
                    }
                }
                Spacer()
            }

            if let fraction = models.downloadProgress(for: release) {
                modelDownloadProgress(fraction: fraction, totalBytes: release.totalBytes)
            } else {
                actionButtons
            }
        }
        .padding(.vertical, 4)
    }

    @ViewBuilder
    private var subtitle: some View {
        if release.files.isEmpty {
            EmptyView()
        } else {
            Text(
                verbatim: "\(release.version) · \(ByteCountFormatter.string(fromByteCount: release.totalBytes, countStyle: .file))"
            )
            .font(.caption)
            .foregroundStyle(.secondary)
        }
    }

    @ViewBuilder
    private var actionButtons: some View {
        HStack {
            Spacer()
            if models.needsDownload(release) {
                Button(models.hasUpdate(release) ? "Оновити" : "Завантажити") {
                    onDownload()
                }
                .buttonStyle(.bordered)
            }
        }
    }
}

struct ModelAuthAlertModifier: ViewModifier {
    @Binding var isPresented: Bool
    var onSignIn: () -> Void

    func body(content: Content) -> some View {
        content
            .alert("Потрібен вхід", isPresented: $isPresented) {
                Button("OK", role: .cancel) {}
                Button("Увійти") { onSignIn() }
            } message: {
                Text(
                    "Щоб завантажувати моделі з домашнього сервера, увійдіть в обліковий запис OpenLife."
                )
            }
    }
}