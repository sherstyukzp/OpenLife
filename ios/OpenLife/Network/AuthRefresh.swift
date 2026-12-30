import Foundation

@MainActor
protocol TokenPersisting: AnyObject {
    var accessToken: String? { get }
    var refreshToken: String? { get }
    func applyTokens(access: String, refresh: String)
    func signOut()
}

enum AuthRefresh {
    /// Set from `OpenLifeApp` so every `APIClient` can retry 401 with the persisted refresh token.
    @MainActor
    static var store: (any TokenPersisting)?

    static func shouldAttemptRefresh(urlString: String, status: Int, hadBearer: Bool) -> Bool {
        guard status == 401, hadBearer else { return false }
        guard let url = URL(string: urlString) else { return false }
        let path = url.path
        return !path.hasSuffix("/auth/refresh")
            && !path.hasSuffix("/auth/token")
            && !path.hasSuffix("/auth/register")
    }

    static func origin(from urlString: String) -> String? {
        guard let url = URL(string: urlString), let scheme = url.scheme, let host = url.host else {
            return nil
        }
        var origin = "\(scheme)://\(host)"
        if let port = url.port {
            origin += ":\(port)"
        }
        return origin
    }
}

actor TokenRefreshGate {
    static let shared = TokenRefreshGate()

    private var inFlight: Task<String, Error>?

    func accessTokenAfterUnauthorized(client: APIClient, requestURL: String) async throws -> String {
        if let inFlight {
            return try await inFlight.value
        }
        let task = Task<String, Error> {
            let origin = AuthRefresh.origin(from: requestURL)
            let refreshToken = await MainActor.run { AuthRefresh.store?.refreshToken }
            guard let origin, let refreshToken, !refreshToken.isEmpty else {
                throw APIClientError.http(401, "Сесію закінчено. Увійдіть знову.")
            }
            do {
                let tokens = try await client.refresh(baseURL: origin, refreshToken: refreshToken)
                await MainActor.run {
                    AuthRefresh.store?.applyTokens(access: tokens.accessToken, refresh: tokens.refreshToken)
                }
                return tokens.accessToken
            } catch APIClientError.http(let code, _) where code == 401 {
                await MainActor.run { AuthRefresh.store?.signOut() }
                throw APIClientError.http(401, "Сесію закінчено. Увійдіть знову.")
            }
        }
        inFlight = task
        defer { inFlight = nil }
        return try await task.value
    }
}

extension SessionStore: TokenPersisting {}
