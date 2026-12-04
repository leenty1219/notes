---
title: "AttributedString.MarkdownSourcePosition"
path: /documentation/foundation/attributedstring/markdownsourceposition
url: https://developer.apple.com/documentation/foundation/attributedstring/markdownsourceposition
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AttributedString.MarkdownSourcePosition

*Structure*

The position of attributed string text in its original Markdown source string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct MarkdownSourcePosition
```

## Topics

### Creating a Markdown Source Position

- [`init(startLine:startColumn:endLine:endColumn:)`](markdownsourceposition/init(startline_startcolumn_endline_endcolumn_)~e3eafc.md) — Creates a Markdown source position instance from its start and end line and column.

### Inspecting Markdown Source Position Properties

- [`startLine`](markdownsourceposition/startline.md) — The line where the text begins in the Markdown source.
- [`startColumn`](markdownsourceposition/startcolumn.md) — The column where the text begins in the Markdown source.
- [`endLine`](markdownsourceposition/endline.md) — The line where the text ends in the Markdown source.
- [`endColumn`](markdownsourceposition/endcolumn.md) — The column where the text ends in the Markdown source.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
