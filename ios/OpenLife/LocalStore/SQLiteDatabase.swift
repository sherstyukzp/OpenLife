import Foundation
import SQLite3

enum SQLiteError: Error, LocalizedError {
    case open(String)
    case exec(String)
    case bind
    case step(String)

    var errorDescription: String? {
        switch self {
        case .open(let m), .exec(let m), .step(let m):
            return m
        case .bind:
            return "Не вдалося записати значення в SQLite"
        }
    }
}

/// Thin SQLite3 wrapper. One file on device is the offline source of truth.
final class SQLiteDatabase {
    private var db: OpaquePointer?

    init(path: String) throws {
        let flags = SQLITE_OPEN_CREATE | SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX
        if sqlite3_open_v2(path, &db, flags, nil) != SQLITE_OK {
            throw SQLiteError.open(lastError())
        }
        try exec("PRAGMA foreign_keys = ON")
        try exec("PRAGMA journal_mode = WAL")
        try exec("PRAGMA busy_timeout = 5000")
    }

    deinit {
        sqlite3_close(db)
    }

    func exec(_ sql: String) throws {
        var err: UnsafeMutablePointer<CChar>?
        let rc = sqlite3_exec(db, sql, nil, nil, &err)
        if let err {
            let message = String(cString: err)
            sqlite3_free(err)
            if rc != SQLITE_OK { throw SQLiteError.exec(message) }
        } else if rc != SQLITE_OK {
            throw SQLiteError.exec(lastError())
        }
    }

    @discardableResult
    func run(_ sql: String, binds: [SQLiteValue] = []) throws -> Int {
        let stmt = try prepare(sql)
        defer { sqlite3_finalize(stmt) }
        try bind(stmt, binds)
        let rc = sqlite3_step(stmt)
        guard rc == SQLITE_DONE || rc == SQLITE_ROW else {
            throw SQLiteError.step(lastError())
        }
        return Int(sqlite3_changes(db))
    }

    func query(_ sql: String, binds: [SQLiteValue] = []) throws -> [SQLiteRow] {
        let stmt = try prepare(sql)
        defer { sqlite3_finalize(stmt) }
        try bind(stmt, binds)
        var rows: [SQLiteRow] = []
        while true {
            let rc = sqlite3_step(stmt)
            if rc == SQLITE_DONE { break }
            guard rc == SQLITE_ROW else { throw SQLiteError.step(lastError()) }
            rows.append(SQLiteRow(stmt: stmt))
        }
        return rows
    }

    func transaction<T>(_ body: () throws -> T) throws -> T {
        try exec("BEGIN IMMEDIATE")
        do {
            let value = try body()
            try exec("COMMIT")
            return value
        } catch {
            try? exec("ROLLBACK")
            throw error
        }
    }

    private func prepare(_ sql: String) throws -> OpaquePointer? {
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK, let stmt else {
            throw SQLiteError.exec(lastError())
        }
        return stmt
    }

    private func bind(_ stmt: OpaquePointer?, _ values: [SQLiteValue]) throws {
        for (index, value) in values.enumerated() {
            let i = Int32(index + 1)
            let rc: Int32
            switch value {
            case .null:
                rc = sqlite3_bind_null(stmt, i)
            case .int(let n):
                rc = sqlite3_bind_int64(stmt, i, n)
            case .text(let s):
                rc = sqlite3_bind_text(stmt, i, s, -1, SQLITE_TRANSIENT)
            }
            guard rc == SQLITE_OK else { throw SQLiteError.bind }
        }
    }

    private func lastError() -> String {
        guard let db, let c = sqlite3_errmsg(db) else { return "SQLite error" }
        return String(cString: c)
    }
}

enum SQLiteValue {
    case null
    case int(Int64)
    case text(String)

    static func opt(_ value: String?) -> SQLiteValue {
        if let value { return .text(value) }
        return .null
    }

    static func bool(_ value: Bool) -> SQLiteValue {
        .int(value ? 1 : 0)
    }
}

struct SQLiteRow {
    private let columns: [String: SQLiteValue]

    init(stmt: OpaquePointer?) {
        var map: [String: SQLiteValue] = [:]
        let count = sqlite3_column_count(stmt)
        for i in 0..<count {
            let name = String(cString: sqlite3_column_name(stmt, i))
            switch sqlite3_column_type(stmt, i) {
            case SQLITE_NULL:
                map[name] = .null
            case SQLITE_INTEGER:
                map[name] = .int(sqlite3_column_int64(stmt, i))
            default:
                if let c = sqlite3_column_text(stmt, i) {
                    map[name] = .text(String(cString: c))
                } else {
                    map[name] = .null
                }
            }
        }
        columns = map
    }

    func string(_ name: String) -> String? {
        switch columns[name] {
        case .text(let s): return s
        default: return nil
        }
    }

    func required(_ name: String) -> String {
        string(name) ?? ""
    }

    func int(_ name: String) -> Int64 {
        switch columns[name] {
        case .int(let n): return n
        case .text(let s): return Int64(s) ?? 0
        default: return 0
        }
    }

    func bool(_ name: String) -> Bool {
        int(name) != 0
    }
}

private let SQLITE_TRANSIENT = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
