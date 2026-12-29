import Foundation

struct ProviderChatClient: Sendable {
    var session: URLSession = .shared

    func complete(
        kind: OwnProviderKind,
        baseURL: String,
        apiKey: String,
        model: String,
        messages: [(role: String, content: String)]
    ) async throws -> String {
        if kind.usesAnthropicMessages {
            return try await anthropic(baseURL: baseURL, apiKey: apiKey, model: model, messages: messages)
        }
        return try await openAI(baseURL: baseURL, apiKey: apiKey, model: model, messages: messages)
    }

    private func openAI(
        baseURL: String,
        apiKey: String,
        model: String,
        messages: [(role: String, content: String)]
    ) async throws -> String {
        let root = LLMURL.normalize(baseURL.isEmpty ? OwnProviderKind.openai.defaultBaseURL : baseURL)
        guard let url = URL(string: root + "/chat/completions") else {
            throw APIClientError.invalidURL
        }
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.timeoutInterval = 45
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("Bearer \(apiKey)", forHTTPHeaderField: "Authorization")
        let body: [String: Any] = [
            "model": model.isEmpty ? "gpt-4o-mini" : model,
            "temperature": 0.2,
            "messages": messages.map { ["role": $0.role, "content": $0.content] },
        ]
        request.httpBody = try JSONSerialization.data(withJSONObject: body)
        let (data, response) = try await session.data(for: request)
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        guard (200..<300).contains(status) else {
            throw APIClientError.http(status, "Провайдер LLM \(status)")
        }
        let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let choices = json?["choices"] as? [[String: Any]]
        let message = choices?.first?["message"] as? [String: Any]
        if let content = message?["content"] as? String, !content.isEmpty {
            return content
        }
        throw APIClientError.decoding
    }

    private func anthropic(
        baseURL: String,
        apiKey: String,
        model: String,
        messages: [(role: String, content: String)]
    ) async throws -> String {
        let root = LLMURL.normalize(baseURL.isEmpty ? OwnProviderKind.anthropic.defaultBaseURL : baseURL)
        guard let url = URL(string: root + "/v1/messages") else {
            throw APIClientError.invalidURL
        }
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.timeoutInterval = 45
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue(apiKey, forHTTPHeaderField: "x-api-key")
        request.setValue("2023-06-01", forHTTPHeaderField: "anthropic-version")
        let filtered = messages.filter { $0.role != "system" }
        let system = messages.first { $0.role == "system" }?.content
        var body: [String: Any] = [
            "model": model.isEmpty ? "claude-sonnet-4-5" : model,
            "max_tokens": 512,
            "messages": filtered.map { ["role": $0.role, "content": $0.content] },
        ]
        if let system, !system.isEmpty {
            body["system"] = system
        }
        request.httpBody = try JSONSerialization.data(withJSONObject: body)
        let (data, response) = try await session.data(for: request)
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        guard (200..<300).contains(status) else {
            throw APIClientError.http(status, "Провайдер LLM \(status)")
        }
        let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let content = json?["content"] as? [[String: Any]]
        if let text = content?.first?["text"] as? String, !text.isEmpty {
            return text
        }
        throw APIClientError.decoding
    }
}

enum ChatSystemPrompt {
    static let text = """
    Ти асистент OpenLife. Відповідай українською, коротко.
    CRUD сутностей роби через JSON-блок:
    ```openlife
    {"reply":"...","actions":[{"op":"create_goal","name":"..."}]}
    ```
    op: create|update|delete|list + _task|_goal|_project|_habit|_note|_book|_account|_category|_transaction|_budget,
    complete_task, log_habit.
    Або {"op":"create","entity":"goal","name":"..."}.
    Інференс на клієнті. Сервер OpenLife лише зберігає дані.
    """
}
