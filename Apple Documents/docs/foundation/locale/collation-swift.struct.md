---
title: "Locale.Collation"
path: /documentation/foundation/locale/collation-swift.struct
url: https://developer.apple.com/documentation/foundation/locale/collation-swift.struct
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Locale.Collation

*Structure*

A type that represents the string sort order used by the locale.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct Collation
```

## Topics

### Creating a collation

- [`init(_:)`](collation-swift.struct/init(__)~00a2b9.md) — Creates a collation from a BCP 47 identifier.
- [`init(stringLiteral:)`](collation-swift.struct/init(stringliteral_)~548cd7.md) — Creates a collation from a BCP 47 identifier as a string literal.

### Examining collation properties

- [`identifier`](collation-swift.struct/identifier.md) — The collation’s BCP 47 identifier.

### Using special-purpose collations

- [`standard`](collation-swift.struct/standard.md) — A collation that provides the default ordering for each language.
- [`searchRules`](collation-swift.struct/searchrules.md) — A collation used for string search.

### Type Properties

- [`availableCollations`](collation-swift.struct/availablecollations.md) — A list of available collations on the system.

### Type Methods

- [`availableCollations(for:)`](collation-swift.struct/availablecollations(for_)~f3ad6c.md) — A list of available collations for the specified `language` in the order that it is most likely to make a difference.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByExtendedGraphemeClusterLiteral`](../../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting ordering components

- [`collation`](collation-swift.property.md) — The string sort order of the locale.
