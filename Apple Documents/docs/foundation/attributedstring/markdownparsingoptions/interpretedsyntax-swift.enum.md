---
title: "AttributedString.MarkdownParsingOptions.InterpretedSyntax"
path: /documentation/foundation/attributedstring/markdownparsingoptions/interpretedsyntax-swift.enum
url: https://developer.apple.com/documentation/foundation/attributedstring/markdownparsingoptions/interpretedsyntax-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.MarkdownParsingOptions.InterpretedSyntax

*Enumeration*

A type that represents the syntax for interpreting a Markdown string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum InterpretedSyntax
```

## Topics

### Syntax Values

- [`AttributedString.MarkdownParsingOptions.InterpretedSyntax.full`](interpretedsyntax-swift.enum/full.md) — A syntax value that interprets the full Markdown syntax and produces all relevant attributes.
- [`AttributedString.MarkdownParsingOptions.InterpretedSyntax.inlineOnly`](interpretedsyntax-swift.enum/inlineonly.md) — A syntax value that parses all Markdown text, but interprets only attributes that apply to inline spans.
- [`AttributedString.MarkdownParsingOptions.InterpretedSyntax.inlineOnlyPreservingWhitespace`](interpretedsyntax-swift.enum/inlineonlypreservingwhitespace.md) — A syntax value that parses all Markdown text, but interprets only attributes that apply to inline spans, preserving white space.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Options

- [`allowsExtendedAttributes`](allowsextendedattributes.md) — A Boolean value that indicates whether parsing allows extensions to Markdown that specify extended attributes.
- [`appliesSourcePositionAttributes`](appliessourcepositionattributes.md) — A Boolean value that indicates whether parsing applies attributes that indicate the position of attributed text in the original Markdown string.
- [`failurePolicy`](failurepolicy-swift.property.md) — The policy for handling a parsing failure.
- [`AttributedString.MarkdownParsingOptions.FailurePolicy`](failurepolicy-swift.enum.md) — A type that represents policies for handling parsing failures.
- [`interpretedSyntax`](interpretedsyntax-swift.property.md) — The syntax for interpreting a Markdown string.
- [`languageCode`](languagecode.md) — The language code for this document.
