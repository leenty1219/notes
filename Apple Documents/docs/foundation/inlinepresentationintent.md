---
title: "InlinePresentationIntent"
path: /documentation/foundation/inlinepresentationintent
url: https://developer.apple.com/documentation/foundation/inlinepresentationintent
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# InlinePresentationIntent

*Structure*

A type that defines presentation intent for runs of characters for traits like emphasis, strikethrough, and code voice.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct InlinePresentationIntent
```

## Topics

### Getting inline presentation types

- [`code`](inlinepresentationintent/code.md) — An intent that represents a code voice presentation.
- [`emphasized`](inlinepresentationintent/emphasized.md) — An intent that represents an emphasized presentation.
- [`lineBreak`](inlinepresentationintent/linebreak.md) — An intent that represents a line break.
- [`softBreak`](inlinepresentationintent/softbreak.md) — An intent that represents a soft line break.
- [`strikethrough`](inlinepresentationintent/strikethrough.md) — An intent that represents a strikethrough presentation.
- [`stronglyEmphasized`](inlinepresentationintent/stronglyemphasized.md) — An intent that represents a strongly emphasized presentation.
- [`inlineHTML`](inlinepresentationintent/inlinehtml.md) — An intent that represents an inline HTML presentation.
- [`blockHTML`](inlinepresentationintent/blockhtml.md) — An intent that represents a block HTML presentation.

### Initializers

- [`init(rawValue:)`](inlinepresentationintent/init(rawvalue_)~856649.md) — Creates an inline presentation intent using the raw value you specify.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.
