import Foundation

struct HealthResponse: Decodable {
    var status: String
    var version: String
}

struct MetaResponse: Decodable {
    var name: String
    var version: String
    var lan: Bool
    var pairing: Bool
    var setupRequired: Bool?
    var hasAdmin: Bool?

    enum CodingKeys: String, CodingKey {
        case name, version, lan, pairing
        case setupRequired = "setup_required"
        case hasAdmin = "has_admin"
    }
}

struct RegisterRequest: Encodable {
    var email: String
    var password: String
    var displayName: String?

    enum CodingKeys: String, CodingKey {
        case email, password
        case displayName = "display_name"
    }
}

struct LoginRequest: Encodable {
    var email: String
    var password: String
}

struct RefreshRequest: Encodable {
    var refreshToken: String

    enum CodingKeys: String, CodingKey {
        case refreshToken = "refresh_token"
    }
}

struct TokenResponse: Decodable {
    var accessToken: String
    var refreshToken: String
    var tokenType: String

    enum CodingKeys: String, CodingKey {
        case accessToken = "access_token"
        case refreshToken = "refresh_token"
        case tokenType = "token_type"
    }
}

struct PairCompleteRequest: Encodable {
    var code: String
    var deviceId: String
    var deviceName: String
    var platform: String

    enum CodingKeys: String, CodingKey {
        case code
        case deviceId = "device_id"
        case deviceName = "device_name"
        case platform
    }
}

struct APIErrorBody: Decodable {
    var error: APIErrorPayload
}

struct APIErrorPayload: Decodable {
    var code: String
    var message: String
}

struct PushRequestBody: Encodable {
    var deviceId: String
    var mutationId: String
    var records: [PushRecordBody]

    enum CodingKeys: String, CodingKey {
        case deviceId = "device_id"
        case mutationId = "mutation_id"
        case records
    }
}

struct PushRecordBody: Encodable {
    var entityType: String
    var clientId: String
    var updatedAt: String
    var isArchived: Bool
    var version: Int64
    var baseVersion: Int64
    var deviceId: String
    var mutationId: String
    var payload: TaskPayload

    enum CodingKeys: String, CodingKey {
        case entityType = "entity_type"
        case clientId = "client_id"
        case updatedAt = "updated_at"
        case isArchived = "is_archived"
        case version
        case baseVersion = "base_version"
        case deviceId = "device_id"
        case mutationId = "mutation_id"
        case payload
    }
}

struct PushResponseBody: Decodable {
    var results: [PushResultBody]
    var syncVersion: Int64

    enum CodingKeys: String, CodingKey {
        case results
        case syncVersion = "sync_version"
    }
}

struct PushResultBody: Decodable {
    var clientId: String
    var status: String
    var serverVersion: Int64

    enum CodingKeys: String, CodingKey {
        case clientId = "client_id"
        case status
        case serverVersion = "server_version"
    }
}

struct PullResponseBody: Decodable {
    var records: [PullRecordBody]
    var syncVersion: Int64
    var hasMore: Bool?
    var nextCursor: Int64?

    enum CodingKeys: String, CodingKey {
        case records
        case syncVersion = "sync_version"
        case hasMore = "has_more"
        case nextCursor = "next_cursor"
    }
}

struct PullRecordBody: Decodable {
    var entityType: String
    var clientId: String
    var updatedAt: String
    var isArchived: Bool?
    var version: Int64
    var payload: TaskPayload?

    enum CodingKeys: String, CodingKey {
        case entityType = "entity_type"
        case clientId = "client_id"
        case updatedAt = "updated_at"
        case isArchived = "is_archived"
        case version
        case payload
    }
}

struct AIConfigResponse: Decodable {
    var enabled: Bool?
    var inference: String?
    var storesKey: Bool?
    var defaultModel: String?
    var sidecar: AISidecarStatus?

    enum CodingKeys: String, CodingKey {
        case enabled
        case inference
        case storesKey = "stores_key"
        case defaultModel = "default_model"
        case sidecar
    }
}

struct AISidecarStatus: Decodable {
    var kind: String?
    var reachable: Bool?
}

struct LlmKeyRequest: Encodable {
    var kind: String
    var baseURL: String?
    var model: String?
    var apiKey: String

    enum CodingKeys: String, CodingKey {
        case kind
        case baseURL = "base_url"
        case model
        case apiKey = "api_key"
    }
}

struct LlmKeyResponse: Decodable {
    var hasKey: Bool?
    var kind: String?
    var baseURL: String?
    var model: String?
    var apiKey: String?

    enum CodingKeys: String, CodingKey {
        case hasKey = "has_key"
        case kind
        case baseURL = "base_url"
        case model
        case apiKey = "api_key"
    }
}

struct ModelCatalog: Decodable, Equatable {
    var models: [ModelRelease]
}

struct ModelRelease: Decodable, Equatable {
    var kind: String
    var version: String
    var format: Int?
    var level: Int?
    var role: String?
    var latest: Bool
    var files: [ModelFile]
}

struct ModelFile: Decodable, Equatable {
    var name: String
    var bytes: Int64
    var sha256: String
    var path: String
}
