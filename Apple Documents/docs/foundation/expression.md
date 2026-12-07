---
title: "Expression"
path: /documentation/foundation/expression
url: https://developer.apple.com/documentation/foundation/expression
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# Expression

*Structure*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
struct Expression<each Input, Output>
```

## Topics

### Initializers

- [`init(_:)`](expression/init(__)~00a2b9.md)

### Instance Properties

- [`expression`](expression/expression.md)
- [`variable`](expression/variable.md)

### Instance Methods

- [`evaluate(_:)`](expression/evaluate(__)~2818c7.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DecodableWithConfiguration`](decodablewithconfiguration.md) — A protocol for types that support decoding when supplied with an additional configuration type.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`EncodableWithConfiguration`](encodablewithconfiguration.md) — A protocol for types that support encoding when supplied with an additional configuration type.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Structures

- [`AsyncCharacterSequence`](asynccharactersequence.md) — An asynchronous sequence of characters.
- [`AsyncLineSequence`](asynclinesequence.md) — An asynchronous sequence of lines of text.
- [`AsyncUnicodeScalarSequence`](asyncunicodescalarsequence.md) — An asychronous sequence of Unicode scalar values.
- [`NSAttributedStringFormattingContextKey`](nsattributedstringformattingcontextkey.md) — A type that represents a key in the formatting context dictionary.
- [`NSKeyValueChangeKey`](nskeyvaluechangekey.md) — The keys that can appear in the change dictionary.
- [`NSKeyValueObservedChange`](nskeyvalueobservedchange.md)
- [`NSKeyValueOperator`](nskeyvalueoperator.md) — These constants define the available array operators. See [Using Collection Operators](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/CollectionOperators.html) for more information.
- [`PresentationIntent`](presentationintent.md) — A type that defines presentation intent for blocks of characters like paragraphs, lists, block quotes, and tables.
