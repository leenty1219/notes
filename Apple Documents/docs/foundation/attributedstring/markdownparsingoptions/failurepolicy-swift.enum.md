---
title: "AttributedString.MarkdownParsingOptions.FailurePolicy"
path: /documentation/foundation/attributedstring/markdownparsingoptions/failurepolicy-swift.enum
url: https://developer.apple.com/documentation/foundation/attributedstring/markdownparsingoptions/failurepolicy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.MarkdownParsingOptions.FailurePolicy

*Enumeration*

A type that represents policies for handling parsing failures.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum FailurePolicy
```

## Topics

### Declaring Failure Policies

- [`AttributedString.MarkdownParsingOptions.FailurePolicy.returnPartiallyParsedIfPossible`](failurepolicy-swift.enum/returnpartiallyparsedifpossible.md) — A policy to return a partially-parsed string, if possible.
- [`AttributedString.MarkdownParsingOptions.FailurePolicy.throwError`](failurepolicy-swift.enum/throwerror.md) — A policy to throw an error from the initializer if parsing fails.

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
- [`interpretedSyntax`](interpretedsyntax-swift.property.md) — The syntax for interpreting a Markdown string.
- [`AttributedString.MarkdownParsingOptions.InterpretedSyntax`](interpretedsyntax-swift.enum.md) — A type that represents the syntax for interpreting a Markdown string.
- [`languageCode`](languagecode.md) — The language code for this document.
