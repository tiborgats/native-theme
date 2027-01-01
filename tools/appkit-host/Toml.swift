// The host's numbers as TOML, in the form of the Rust probe's probe.toml: a
// query AppKit gave no answer to is the text `unavailable: <reason>`.

import AppKit

indirect enum Value {
    case text(String)
    case number(Double)
    case integer(Int)
    case flag(Bool)
    case list([Value])
    case table(Table)

    static func unavailable(_ reason: String) -> Value { .text("unavailable: \(reason)") }
}

/// A table that keeps its keys in the order they were first set.
final class Table {
    private(set) var entries: [(key: String, value: Value)] = []

    subscript(key: String) -> Value? {
        get { entries.first(where: { $0.key == key })?.value }
        set {
            let index = entries.firstIndex(where: { $0.key == key })
            if let newValue {
                if let index { entries[index].value = newValue } else { entries.append((key, newValue)) }
            } else if let index {
                entries.remove(at: index)
            }
        }
    }

    /// The table at `key`, made where there is none.
    func sub(_ key: String) -> Table {
        if case .table(let found)? = self[key] { return found }
        let made = Table()
        self[key] = .table(made)
        return made
    }
}

func num(_ value: CGFloat) -> Value { .number(Double(value)) }

func nums(_ values: [Double]) -> Value { .list(values.map { Value.number($0) }) }

func sizeValue(_ size: CGSize) -> Value { nums([Double(size.width), Double(size.height)]) }

func pointValue(_ point: CGPoint) -> Value { nums([Double(point.x), Double(point.y)]) }

/// `[x, y, width, height]`.
func rectValue(_ rect: CGRect) -> Value {
    nums([Double(rect.origin.x), Double(rect.origin.y), Double(rect.size.width), Double(rect.size.height)])
}

/// `[top, left, bottom, right]`.
func insetsValue(_ insets: NSEdgeInsets) -> Value {
    nums([Double(insets.top), Double(insets.left), Double(insets.bottom), Double(insets.right)])
}

private func quoted(_ text: String) -> String {
    var out = "\""
    for scalar in text.unicodeScalars {
        switch scalar {
        case "\"": out += "\\\""
        case "\\": out += "\\\\"
        case "\n": out += "\\n"
        case "\t": out += "\\t"
        default:
            if scalar.value < 0x20 || scalar.value == 0x7f {
                out += String(format: "\\u%04X", scalar.value)
            } else {
                out.unicodeScalars.append(scalar)
            }
        }
    }
    return out + "\""
}

private func keyText(_ key: String) -> String {
    let bare = !key.isEmpty
        && key.unicodeScalars.allSatisfy { scalar in
            scalar.isASCII
                && (CharacterSet.alphanumerics.contains(scalar) || scalar == "_" || scalar == "-")
        }
    return bare ? key : quoted(key)
}

private func numberText(_ value: Double) -> String {
    if value.isNaN { return "nan" }
    if value.isInfinite { return value > 0 ? "inf" : "-inf" }
    var text = String(format: "%.4f", value)
    while text.hasSuffix("0") && !text.hasSuffix(".0") { text.removeLast() }
    return text
}

private func inline(_ value: Value) -> String {
    switch value {
    case .text(let text): return quoted(text)
    case .number(let number): return numberText(number)
    case .integer(let integer): return String(integer)
    case .flag(let flag): return flag ? "true" : "false"
    case .list(let values): return "[" + values.map { inline($0) }.joined(separator: ", ") + "]"
    case .table(let table):
        return "{ " + table.entries.map { keyText($0.key) + " = " + inline($0.value) }.joined(separator: ", ") + " }"
    }
}

/// `table` as TOML text, its sub-tables under headers that begin with `path`.
func tomlText(_ table: Table, path: [String]) -> String {
    var plain = ""
    var below = ""
    for entry in table.entries {
        if case .table(let inner) = entry.value {
            below += tomlText(inner, path: path + [entry.key])
        } else {
            plain += keyText(entry.key) + " = " + inline(entry.value) + "\n"
        }
    }
    if path.isEmpty { return plain + below }
    if plain.isEmpty && !below.isEmpty { return below }
    return "\n[" + path.map { keyText($0) }.joined(separator: ".") + "]\n" + plain + below
}
