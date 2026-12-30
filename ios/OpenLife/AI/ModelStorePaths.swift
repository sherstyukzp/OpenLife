import Foundation

enum ModelStorePaths {
  static var applicationSupportRoot: URL {
    FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
  }

  static var modelsRoot: URL {
    applicationSupportRoot.appendingPathComponent("OpenLife/Models", isDirectory: true)
  }
}