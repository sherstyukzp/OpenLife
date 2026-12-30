import Foundation

extension ModelRelease {
    var rowID: String {
        "\(kind)|\(version)|\(role ?? "")|\(level ?? 0)"
    }

    var totalBytes: Int64 {
        files.reduce(0) { $0 + $1.bytes }
    }

    var voiceDisplayTitle: String {
        switch role?.lowercased() {
        case "recognition", "stt":
            return "Parakeet TDT v3"
        case "synthesis", "tts":
            return "Supertonic 3"
        default:
            return version
        }
    }

    var commandLevelTitle: String {
        switch level ?? 1 {
        case 1: return "Light"
        case 2: return "Medium"
        case 3: return "Heavy"
        default: return "Рівень \(level ?? 0)"
        }
    }

    static func placeholderCommand(level: Int) -> ModelRelease {
        ModelRelease(
            kind: "command",
            version: "",
            format: nil,
            level: level,
            role: nil,
            latest: false,
            files: []
        )
    }
}