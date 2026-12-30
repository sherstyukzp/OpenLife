import Combine
import Foundation
import os

/// TacticMap `NLUModelStore.DownloadProgress`: async `URLSession.download` only
/// reports bytes through the task's `countOfBytesReceived` KVO publisher.
final class ByteDownloadProgress: NSObject, URLSessionTaskDelegate, Sendable {
    private let progress: @Sendable (Int64, Int64) -> Void
    private let observation = OSAllocatedUnfairLock<AnyCancellable?>(uncheckedState: nil)

    init(_ progress: @escaping @Sendable (Int64, Int64) -> Void) {
        self.progress = progress
    }

    func urlSession(_ session: URLSession, didCreateTask task: URLSessionTask) {
        observation.withLock { $0 = task.publisher(for: \.countOfBytesReceived).sink { [weak task, progress] received in
            let expected = task?.countOfBytesExpectedToReceive ?? 0
            progress(received, expected)
        } }
    }
}
