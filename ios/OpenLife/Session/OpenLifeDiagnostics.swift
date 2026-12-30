import Foundation
import os

/// Structured NLU / model-store diagnostics for Console and Developer Mode export.
@MainActor
enum OpenLifeDiagnostics {
  static let subsystem = "com.ukropsoft.OpenLife"
  private static let modelsLogger = Logger(subsystem: subsystem, category: "Models")
  private static let nluLogger = Logger(subsystem: subsystem, category: "NLU")
  private static let chatLogger = Logger(subsystem: subsystem, category: "Chat")

  private static let maxBufferedLines = 400
  private(set) static var lines: [String] = []

  static func record(_ category: Category, _ message: String) {
    let line = "\(timestamp()) [\(category.rawValue)] \(message)"
    lines.insert(line, at: 0)
    if lines.count > maxBufferedLines {
      lines.removeLast(lines.count - maxBufferedLines)
    }
    switch category {
    case .models:
      modelsLogger.notice("\(message, privacy: .public)")
    case .nlu:
      nluLogger.notice("\(message, privacy: .public)")
    case .chat:
      chatLogger.notice("\(message, privacy: .public)")
    }
  }

  static func redactToken(_ token: String?) -> String {
    guard let token, !token.isEmpty else { return "<none>" }
    if token.count <= 8 { return "<redacted>" }
    let prefix = token.prefix(4)
    return "\(prefix)…(\(token.count) chars)"
  }

  static func copyText() -> String {
    lines.reversed().joined(separator: "\n")
  }

  static func clear() {
    lines = []
  }

  enum Category: String, Sendable {
    case models = "Models"
    case nlu = "NLU"
    case chat = "Chat"
  }

  private static func timestamp() -> String {
    let formatter = ISO8601DateFormatter()
    formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    return formatter.string(from: Date())
  }
}