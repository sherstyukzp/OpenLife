import SwiftUI

/// Icon row pattern borrowed from TacticMap `SettingsCellView`.
struct OpenLifeSettingsRow: View {
    var icon: String
    var title: String
    var color: Color

    var body: some View {
        HStack(alignment: .center, spacing: 12) {
            Image(systemName: icon)
                .foregroundStyle(.white)
                .frame(width: 30, height: 30)
                .background(color)
                .clipShape(RoundedRectangle(cornerRadius: 6, style: .continuous))
            Text(title)
        }
        .padding(.vertical, 3)
    }
}