---
title: "PredicateExpressions.KeyPath"
path: /documentation/foundation/predicateexpressions/keypath
url: https://developer.apple.com/documentation/foundation/predicateexpressions/keypath
kind: struct
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# PredicateExpressions.KeyPath

*Structure*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct KeyPath<Root, Output> where Root : PredicateExpression
```

## Topics

### Initializers

- [`init(root:keyPath:)`](keypath/init(root_keypath_)~25ac17.md)

### Instance Properties

- [`keyPath`](keypath/keypath.md)
- [`kind`](keypath/kind.md)
- [`root`](keypath/root.md)

### Enumerations

- [`PredicateExpressions.KeyPath.CommonKeyPathKind`](keypath/commonkeypathkind.md)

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
