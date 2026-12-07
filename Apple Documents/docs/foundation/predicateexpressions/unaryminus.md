---
title: "PredicateExpressions.UnaryMinus"
path: /documentation/foundation/predicateexpressions/unaryminus
url: https://developer.apple.com/documentation/foundation/predicateexpressions/unaryminus
kind: struct
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# PredicateExpressions.UnaryMinus

*Structure*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct UnaryMinus<Wrapped> where Wrapped : PredicateExpression, Wrapped.Output : SignedNumeric
```

## Topics

### Initializers

- [`init(_:)`](unaryminus/init(__)~00a2b9.md)

### Instance Properties

- [`wrapped`](unaryminus/wrapped.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`PredicateExpression`](../predicateexpression.md) — A component expression that makes up part of a predicate.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`StandardPredicateExpression`](../standardpredicateexpression.md) — A component expression that makes up part of a predicate, and that’s supported by the standard predicate type.
