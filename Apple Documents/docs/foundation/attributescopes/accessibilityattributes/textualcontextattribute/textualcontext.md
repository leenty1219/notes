---
title: "AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext"
path: /documentation/foundation/attributescopes/accessibilityattributes/textualcontextattribute/textualcontext
url: https://developer.apple.com/documentation/foundation/attributescopes/accessibilityattributes/textualcontextattribute/textualcontext
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext

*Enumeration*

Textual context that assistive technologies can use to improve the presentation of spoken text.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum TextualContext
```

## Topics

### Enumeration Cases

- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext.console`](textualcontext/console.md) — Text used for input, like in the Terminal app.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext.fileSystem`](textualcontext/filesystem.md) — Text used for a file name or path, like in the Files app.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext.messaging`](textualcontext/messaging.md) — Text used in a message, like in the Messages app.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext.narrative`](textualcontext/narrative.md) — Text of long form reading content, like in the Books or News app.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext.plain`](textualcontext/plain.md) — Text that has no specific context.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext.sourceCode`](textualcontext/sourcecode.md) — Text used in source code, like in Swift Playgrounds.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext.spreadsheet`](textualcontext/spreadsheet.md) — Text used in a grid of data, like in the Numbers app.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute.TextualContext.wordProcessing`](textualcontext/wordprocessing.md) — Text used in a document, like in the Pages app.

## Relationships

### Conforms To

- [`Copyable`](../../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
