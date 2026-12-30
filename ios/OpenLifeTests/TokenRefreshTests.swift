import XCTest
@testable import OpenLife

final class TokenRefreshTests: XCTestCase {
    func testShouldAttemptRefreshOnBearer401() {
        XCTAssertTrue(
            AuthRefresh.shouldAttemptRefresh(
                urlString: "http://127.0.0.1:8787/v1/users/me",
                status: 401,
                hadBearer: true
            )
        )
        XCTAssertFalse(
            AuthRefresh.shouldAttemptRefresh(
                urlString: "http://127.0.0.1:8787/v1/auth/refresh",
                status: 401,
                hadBearer: true
            )
        )
        XCTAssertFalse(
            AuthRefresh.shouldAttemptRefresh(
                urlString: "http://127.0.0.1:8787/v1/users/me",
                status: 401,
                hadBearer: false
            )
        )
        XCTAssertFalse(
            AuthRefresh.shouldAttemptRefresh(
                urlString: "http://127.0.0.1:8787/v1/users/me",
                status: 403,
                hadBearer: true
            )
        )
    }

    func testOriginFromRequestURL() {
        XCTAssertEqual(
            AuthRefresh.origin(from: "http://10.0.0.12:8787/v1/users/me"),
            "http://10.0.0.12:8787"
        )
        XCTAssertEqual(
            AuthRefresh.origin(from: "https://openlife.example/v1/sync/pull"),
            "https://openlife.example"
        )
    }

    func testUnauthorizedGetRetriesAfterRefresh() async throws {
        MockURLProtocol.handler = { request in
            let path = request.url?.path ?? ""
            if path.hasSuffix("/v1/users/me") {
                let auth = request.value(forHTTPHeaderField: "Authorization") ?? ""
                if auth.contains("new-access") {
                    return (200, #"{"id":"u1","email":"a@b.c","display_name":null,"role":"user"}"#)
                }
                return (401, #"{"error":{"message":"Невалідний токен"}}"#)
            }
            if path.hasSuffix("/v1/auth/refresh") {
                return (
                    200,
                    #"{"access_token":"new-access","refresh_token":"new-refresh","token_type":"bearer","expires_in":3600}"#
                )
            }
            return (404, "{}")
        }
        defer { MockURLProtocol.handler = nil }

        let config = URLSessionConfiguration.ephemeral
        config.protocolClasses = [MockURLProtocol.self]
        var client = APIClient()
        client.session = URLSession(configuration: config)

        let store = await MainActor.run { () -> FakeTokenStore in
            let store = FakeTokenStore(access: "expired", refresh: "refresh-1")
            AuthRefresh.store = store
            return store
        }

        let me = try await client.usersMe(baseURL: "http://127.0.0.1:8787", token: "expired")
        XCTAssertEqual(me.email, "a@b.c")
        let persisted = await MainActor.run { () -> (String?, String?) in
            let tokens = (store.accessToken, store.refreshToken)
            AuthRefresh.store = nil
            return tokens
        }
        XCTAssertEqual(persisted.0, "new-access")
        XCTAssertEqual(persisted.1, "new-refresh")
    }
}

@MainActor
private final class FakeTokenStore: TokenPersisting {
    var accessToken: String?
    var refreshToken: String?

    init(access: String?, refresh: String?) {
        accessToken = access
        refreshToken = refresh
    }

    func applyTokens(access: String, refresh: String) {
        accessToken = access
        refreshToken = refresh
    }

    func signOut() {
        accessToken = nil
        refreshToken = nil
    }
}

final class MockURLProtocol: URLProtocol {
    static var handler: ((URLRequest) -> (Int, String))?

    override class func canInit(with request: URLRequest) -> Bool { true }
    override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

    override func startLoading() {
        guard let handler = MockURLProtocol.handler else {
            client?.urlProtocol(self, didFailWithError: URLError(.badServerResponse))
            return
        }
        let (status, body) = handler(request)
        let data = Data(body.utf8)
        let response = HTTPURLResponse(
            url: request.url!,
            statusCode: status,
            httpVersion: "HTTP/1.1",
            headerFields: ["Content-Type": "application/json"]
        )!
        client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
        client?.urlProtocol(self, didLoad: data)
        client?.urlProtocolDidFinishLoading(self)
    }

    override func stopLoading() {}
}
