import SwiftUI
import UIKit
import UniformTypeIdentifiers

/// Settings → Режим розробника: the requests answered «ні».
struct DeveloperReportsView: View {
    @Bindable var developerMode: DeveloperModeStore
    @State private var confirmsClear = false
    @State private var copies = 0

    var body: some View {
        List {
            if developerMode.isEnabled {
                diagnosticsSection
            }
            ForEach(developerMode.reports) { report in
                DeveloperReportRow(report: report)
            }
            .onDelete { offsets in
                developerMode.remove(Set(offsets.map { developerMode.reports[$0].id }))
            }
        }
        .overlay {
            if developerMode.reports.isEmpty {
                ContentUnavailableView {
                    Label("Немає помилкових відповідей", systemImage: "checkmark.bubble")
                } description: {
                    Text("Коли після відповіді моделі натискаєте «Ні», запит з’являється тут.")
                }
            }
        }
        .navigationTitle("Помилкові відповіді")
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                if developerMode.isEnabled || !developerMode.reports.isEmpty {
                    Button("Копіювати", systemImage: "doc.on.doc") {
                        let bundle = developerMode.exportBundle()
                        UIPasteboard.general.string = String(
                            decoding: DeveloperModeStore.jsonExport(bundle),
                            as: UTF8.self
                        )
                        copies += 1
                    }
                    .accessibilityIdentifier("copyNluReports")
                    .sensoryFeedback(.success, trigger: copies)
                    ShareLink(
                        item: DeveloperReportsFile(bundle: developerMode.exportBundle()),
                        preview: SharePreview("Помилкові відповіді")
                    )
                    Button("Видалити все", systemImage: "trash", role: .destructive) {
                        confirmsClear = true
                    }
                    .confirmationDialog("Видалити все", isPresented: $confirmsClear) {
                        Button("Видалити все", role: .destructive) { developerMode.removeAll() }
                    }
                }
            }
        }
        .onAppear { developerMode.load() }
    }

    private var diagnosticsSection: some View {
        Section {
            if OpenLifeDiagnostics.lines.isEmpty {
                Text("Події з’являться після завантаження моделі або чату «На пристрої».")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } else {
                ForEach(Array(OpenLifeDiagnostics.lines.prefix(40).enumerated()), id: \.offset) { _, line in
                    Text(verbatim: line)
                        .font(.caption2.monospaced())
                        .textSelection(.enabled)
                }
            }
            Button("Копіювати журнал", systemImage: "doc.on.doc") {
                UIPasteboard.general.string = OpenLifeDiagnostics.copyText()
                copies += 1
            }
            Button("Очистити журнал", systemImage: "trash", role: .destructive) {
                OpenLifeDiagnostics.clear()
            }
        } header: {
            Text("Журнал NLU / моделей")
        } footer: {
            Text("У Xcode Console: фільтр підсистеми com.ukropsoft.OpenLife або категорії NLU / Models / Chat.")
        }
    }
}

private struct DeveloperReportsFile: Transferable {
    let bundle: DeveloperExportBundle

    static var transferRepresentation: some TransferRepresentation {
        FileRepresentation(exportedContentType: .json) { file in
            let url = FileManager.default.temporaryDirectory
                .appendingPathComponent("openlife-nlu-reports.json")
            try DeveloperModeStore.jsonExport(file.bundle).write(
                to: url,
                options: [.atomic]
            )
            return SentTransferredFile(url)
        }
    }
}

private struct DeveloperReportRow: View {
    let report: DeveloperReport

    private static func summary(of reading: DeveloperReport.Reading) -> String {
        let slots = reading.slots.sorted { $0.key < $1.key }.map { "\($0.key)=\($0.value)" }
        return ([reading.intent, "\(Int((reading.confidence * 100).rounded()))%"] + slots)
            .joined(separator: " ")
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(spacing: 4) {
                if report.isVoice { Image(systemName: "mic.fill") }
                Text(report.date, format: .dateTime.day().month().hour().minute())
                Text(verbatim: "· \(report.assistant)").lineLimit(1)
                if let model = report.commandModel {
                    Text(verbatim: "· \(model)").lineLimit(1)
                }
            }
            .font(.caption)
            .foregroundStyle(.secondary)
            ForEach(Array(report.lines.enumerated()), id: \.offset) { _, line in
                switch line.kind {
                case .user:
                    Text(verbatim: line.text).font(.body.weight(.semibold))
                case .assistant:
                    Text(verbatim: line.text)
                }
            }
            if let comment = report.comment {
                Label { Text(verbatim: comment) } icon: { Image(systemName: "text.bubble") }
                    .foregroundStyle(.orange)
            }
            ForEach(Array(report.readings.enumerated()), id: \.offset) { _, reading in
                Text(verbatim: Self.summary(of: reading))
                    .font(.caption.monospaced())
                    .foregroundStyle(.secondary)
            }
        }
        .textSelection(.enabled)
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("nluReportRow")
    }
}
