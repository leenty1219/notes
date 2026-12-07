---
title: "Locale.Subdivision"
path: /documentation/foundation/locale/subdivision-swift.struct
url: https://developer.apple.com/documentation/foundation/locale/subdivision-swift.struct
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Locale.Subdivision

*Structure*

A type that represents a subdivision of a region, such as a state in the US or a province in Canada.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct Subdivision
```

## Topics

### Creating a subdivision

- [`init(_:)`](subdivision-swift.struct/init(__)~00a2b9.md) — Creates a sudivision from a Unicode identifier.
- [`subdivision(for:)`](subdivision-swift.struct/subdivision(for_)~56fac2.md) — Returns the subdivision representing the given region as a whole.
- [`init(stringLiteral:)`](subdivision-swift.struct/init(stringliteral_)~548cd7.md) — Creates a sudivision from a Unicode identifier as a string literal.

### Examining subdivision properties

- [`identifier`](subdivision-swift.struct/identifier.md) — The subdivision’s Unicode identifier.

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

### Getting region components

- [`region`](region-swift.property.md) — The region used by the locale.
- [`Locale.Region`](region-swift.struct.md) — A type that represents a geographic region, for use in specifying a locale or language.
- [`subdivision`](subdivision-swift.property.md) — The optional subdivision of the region used by this locale.
- [`variant`](variant-swift.property.md) — An optional variant used by the locale.
- [`Locale.Variant`](variant-swift.struct.md) — A type that represents a locale’s language variant.
