import Foundation

enum APIClientError: Error, LocalizedError {
    case invalidURL
    case http(Int, String)
    case decoding
    case unreachable

    var errorDescription: String? {
        switch self {
        case .invalidURL:
            return "Невалідний URL хоста"
        case .http(_, let message):
            return message
        case .decoding:
            return "Невалідна відповідь сервера"
        case .unreachable:
            return "Хост OpenLife недоступний"
        }
    }
}

struct APIClient: Sendable {
    var session: URLSession = .shared

    func health(baseURL: String) async -> Bool {
        guard let url = URL(string: baseURL + "/health") else { return false }
        var request = URLRequest(url: url)
        request.timeoutInterval = 3
        do {
            let (_, response) = try await session.data(for: request)
            return (response as? HTTPURLResponse)?.statusCode == 200
        } catch {
            return false
        }
    }

    func meta(baseURL: String) async throws -> MetaResponse {
        try await get(baseURL + "/v1/meta")
    }

    func usersMe(baseURL: String, token: String) async throws -> UserMeResponse {
        try await get(baseURL + "/v1/users/me", token: token)
    }

    func patchUsersMe(baseURL: String, token: String, displayName: String) async throws -> UserMeResponse {
        try await send(
            baseURL + "/v1/users/me",
            method: "PATCH",
            body: UserMePatch(displayName: displayName),
            token: token
        )
    }

    func listApiKeys(baseURL: String, token: String) async throws -> [ApiKeyListItem] {
        try await get(baseURL + "/v1/auth/api-keys", token: token)
    }

    func createApiKey(baseURL: String, token: String, name: String) async throws -> ApiKeyCreatedResponse {
        try await post(baseURL + "/v1/auth/api-keys", body: ApiKeyCreateRequest(name: name), token: token)
    }

    func revokeApiKey(baseURL: String, token: String, id: String) async throws {
        let _: EmptyResponse = try await send(
            baseURL + "/v1/auth/api-keys/\(id)",
            method: "DELETE",
            body: Optional<EmptyBody>.none,
            token: token
        )
    }

    func register(
        baseURL: String,
        email: String,
        password: String,
        displayName: String?
    ) async throws -> TokenResponse {
        try await post(baseURL + "/v1/auth/register", body: RegisterRequest(
            email: email,
            password: password,
            displayName: displayName
        ))
    }

    func login(baseURL: String, email: String, password: String) async throws -> TokenResponse {
        try await post(baseURL + "/v1/auth/token", body: LoginRequest(email: email, password: password))
    }

    func refresh(baseURL: String, refreshToken: String) async throws -> TokenResponse {
        try await post(baseURL + "/v1/auth/refresh", body: RefreshRequest(refreshToken: refreshToken))
    }

    func pairComplete(baseURL: String, code: String, deviceId: String, deviceName: String) async throws -> TokenResponse {
        try await post(baseURL + "/v1/auth/pair/complete", body: PairCompleteRequest(
            code: code,
            deviceId: deviceId,
            deviceName: deviceName,
            platform: "ios"
        ))
    }

    func push(baseURL: String, token: String, body: PushRequestBody) async throws -> PushResponseBody {
        try await post(baseURL + "/v1/sync/push", body: body, token: token)
    }

    func pull(baseURL: String, token: String, since: Int64) async throws -> PullResponseBody {
        try await get(baseURL + "/v1/sync/pull?since_version=\(since)", token: token)
    }

    func aiConfig(baseURL: String, token: String) async throws -> AIConfigResponse {
        try await get(baseURL + "/v1/ai/config", token: token)
    }

    func llmKey(baseURL: String, token: String) async throws -> LlmKeyResponse {
        try await get(baseURL + "/v1/ai/key", token: token)
    }

    func putLlmKey(baseURL: String, token: String, body: LlmKeyRequest) async throws -> LlmKeyResponse {
        try await send(baseURL + "/v1/ai/key", method: "PUT", body: body, token: token)
    }

    func listModels(baseURL: String, token: String) async throws -> ModelCatalog {
        try await get(baseURL + "/v1/models", token: token)
    }

    func downloadModel(
        baseURL: String,
        path: String,
        token: String,
        onBytes: (@Sendable (Int64, Int64) -> Void)? = nil,
        allowRefresh: Bool = true
    ) async throws -> URL {
        guard let url = URL(string: baseURL + path) else { throw APIClientError.invalidURL }
        var request = URLRequest(url: url)
        request.timeoutInterval = 600
        request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        let (temp, response): (URL, URLResponse)
        if let onBytes {
            let delegate = ByteDownloadProgress(onBytes)
            (temp, response) = try await session.download(for: request, delegate: delegate)
        } else {
            (temp, response) = try await session.download(for: request)
        }
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        if allowRefresh,
           AuthRefresh.shouldAttemptRefresh(urlString: url.absoluteString, status: status, hadBearer: true)
        {
            let access = try await TokenRefreshGate.shared.accessTokenAfterUnauthorized(
                client: self,
                requestURL: url.absoluteString
            )
            return try await downloadModel(
                baseURL: baseURL,
                path: path,
                token: access,
                onBytes: onBytes,
                allowRefresh: false
            )
        }
        guard (200..<300).contains(status) else {
            throw APIClientError.http(status, "HTTP \(status)")
        }
        let kept = FileManager.default.temporaryDirectory.appendingPathComponent("ol-model-\(UUID().uuidString)")
        if FileManager.default.fileExists(atPath: kept.path) {
            try FileManager.default.removeItem(at: kept)
        }
        try FileManager.default.moveItem(at: temp, to: kept)
        return kept
    }

    func firstReachableHost(_ candidates: [String]) async -> String? {
        for url in candidates {
            if await health(baseURL: url) { return url }
        }
        return nil
    }

    private func get<T: Decodable>(_ urlString: String, token: String? = nil) async throws -> T {
        try await send(urlString, method: "GET", body: Optional<EmptyBody>.none, token: token)
    }

    private func post<Body: Encodable, T: Decodable>(
        _ urlString: String,
        body: Body,
        token: String? = nil
    ) async throws -> T {
        try await send(urlString, method: "POST", body: body, token: token)
    }

    private func send<Body: Encodable, T: Decodable>(
        _ urlString: String,
        method: String,
        body: Body?,
        token: String?,
        allowRefresh: Bool = true
    ) async throws -> T {
        guard let url = URL(string: urlString) else { throw APIClientError.invalidURL }
        var request = URLRequest(url: url)
        request.httpMethod = method
        request.timeoutInterval = 15
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        if let token {
            request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        }
        if let body {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
            request.httpBody = try JSONEncoder().encode(body)
        }
        let data: Data
        let response: URLResponse
        do {
            (data, response) = try await session.data(for: request)
        } catch {
            throw APIClientError.unreachable
        }
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        if status == 501 {
            throw APIClientError.http(501, "Ще не реалізовано")
        }
        if allowRefresh,
           AuthRefresh.shouldAttemptRefresh(urlString: urlString, status: status, hadBearer: token != nil)
        {
            let access = try await TokenRefreshGate.shared.accessTokenAfterUnauthorized(
                client: self,
                requestURL: urlString
            )
            return try await send(urlString, method: method, body: body, token: access, allowRefresh: false)
        }
        guard (200..<300).contains(status) else {
            if let parsed = try? JSONDecoder().decode(APIErrorBody.self, from: data) {
                throw APIClientError.http(status, parsed.error.message)
            }
            throw APIClientError.http(status, "HTTP \(status)")
        }
        do {
            return try JSONDecoder().decode(T.self, from: data)
        } catch {
            throw APIClientError.decoding
        }
    }
}

private struct EmptyBody: Encodable {}
private struct EmptyResponse: Decodable {}
