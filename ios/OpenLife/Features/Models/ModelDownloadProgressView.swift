import SwiftUI

/// Shared download progress row (TacticMap `speechDownloadProgress` parity).
@ViewBuilder
func modelDownloadProgress(fraction: Double, totalBytes: Int64) -> some View {
    VStack(alignment: .leading, spacing: 6) {
        ProgressView(value: fraction)
        HStack {
            Text("Завантаження…")
            Spacer()
            if totalBytes > 0 {
                let left = Int64((1 - fraction) * Double(totalBytes))
                Text(
                    "\(Int(fraction * 100))%, \(ByteCountFormatter.string(fromByteCount: left, countStyle: .file)) залишилось"
                )
                .foregroundStyle(.secondary)
            } else {
                Text("\(Int(fraction * 100))%")
                    .foregroundStyle(.secondary)
            }
        }
        .font(.caption)
    }
}