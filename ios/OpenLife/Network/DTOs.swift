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
    var mcpURL: String?

    enum CodingKeys: String, CodingKey {
        case name, version, lan, pairing
        case setupRequired = "setup_required"
        case hasAdmin = "has_admin"
        case mcpURL = "mcp_url"
    }
}

struct UserMeResponse: Decodable, Equatable {
    var id: String
    var email: String
    var displayName: String?
    var role: String

    init(id: String, email: String, displayName: String?, role: String = "user") {
        self.id = id
        self.email = email
        self.displayName = displayName
        self.role = role
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: FlexibleKey.self)
        guard let decodedId = container.decodeFlexibleString(keys: ["id"]) else {
            throw DecodingError.keyNotFound(
                FlexibleKey("id"),
                .init(codingPath: decoder.codingPath, debugDescription: "id")
            )
        }
        guard let decodedEmail = container.decodeFlexibleString(keys: ["email"]) else {
            throw DecodingError.keyNotFound(
                FlexibleKey("email"),
                .init(codingPath: decoder.codingPath, debugDescription: "email")
            )
        }
        id = decodedId
        email = decodedEmail
        displayName = container.decodeFlexibleString(keys: ["display_name", "displayName", "name"])
        role = container.decodeFlexibleString(keys: ["role"]) ?? "user"
    }
}

struct UserMePatch: Encodable, Equatable {
    var displayName: String

    enum CodingKeys: String, CodingKey {
        case displayName = "display_name"
    }
}

private struct FlexibleKey: CodingKey {
    var stringValue: String
    var intValue: Int? { nil }

    init(_ string: String) { stringValue = string }
    init?(stringValue: String) { self.stringValue = stringValue }
    init?(intValue: Int) { return nil }
}

private extension KeyedDecodingContainer where K == FlexibleKey {
    func decodeFlexibleString(keys: [String]) -> String? {
        for key in keys {
            if let value = try? decode(String.self, forKey: FlexibleKey(key)) {
                let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
                if !trimmed.isEmpty { return trimmed }
            }
        }
        return nil
    }
}

struct ApiKeyListItem: Decodable, Identifiable, Equatable {
    var id: String
    var name: String
    var prefix: String
    var createdAt: String
    var revokedAt: String?

    enum CodingKeys: String, CodingKey {
        case id, name, prefix
        case createdAt = "created_at"
        case revokedAt = "revoked_at"
    }

    var keyPreview: String { "ol_\(prefix)_…" }
}

struct ApiKeyCreateRequest: Encodable {
    var name: String
}

struct ApiKeyCreatedResponse: Decodable {
    var id: String
    var name: String
    var prefix: String
    var key: String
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
    var payload: JSONValue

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

enum JSONValue: Codable, Equatable, Sendable {
    case string(String)
    case number(Double)
    case bool(Bool)
    case object([String: JSONValue])
    case array([JSONValue])
    case null

    init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if container.decodeNil() {
            self = .null
        } else if let value = try? container.decode(Bool.self) {
            self = .bool(value)
        } else if let value = try? container.decode(Int64.self) {
            self = .number(Double(value))
        } else if let value = try? container.decode(Double.self) {
            self = .number(value)
        } else if let value = try? container.decode(String.self) {
            self = .string(value)
        } else if let value = try? container.decode([String: JSONValue].self) {
            self = .object(value)
        } else if let value = try? container.decode([JSONValue].self) {
            self = .array(value)
        } else {
            self = .null
        }
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        switch self {
        case .string(let value):
            try container.encode(value)
        case .number(let value):
            if value.rounded() == value, let intValue = Int64(exactly: value) {
                try container.encode(intValue)
            } else {
                try container.encode(value)
            }
        case .bool(let value):
            try container.encode(value)
        case .object(let value):
            try container.encode(value)
        case .array(let value):
            try container.encode(value)
        case .null:
            try container.encodeNil()
        }
    }

    static func parse(_ raw: String) -> JSONValue {
        guard let data = raw.data(using: .utf8),
              let value = try? JSONDecoder().decode(JSONValue.self, from: data) else {
            return .object([:])
        }
        return value
    }

    func jsonString() -> String {
        guard let data = try? JSONEncoder().encode(self),
              let raw = String(data: data, encoding: .utf8) else {
            return "{}"
        }
        return raw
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
    var payload: JSONValue?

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
