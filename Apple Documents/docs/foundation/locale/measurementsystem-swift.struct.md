---
title: "Locale.MeasurementSystem"
path: /documentation/foundation/locale/measurementsystem-swift.struct
url: https://developer.apple.com/documentation/foundation/locale/measurementsystem-swift.struct
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Locale.MeasurementSystem

*Structure*

A type that represents the measurement system used by a locale, like metric or the US system.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct MeasurementSystem
```

## Topics

### Creating a measurement system instance

- [`init(_:)`](measurementsystem-swift.struct/init(__)~00a2b9.md) — Creates a measurement system instance from a BCP 47 identifier.
- [`init(stringLiteral:)`](measurementsystem-swift.struct/init(stringliteral_)~548cd7.md) — Creates a measurement system instance from a BCP 47 identifier as a string literal.

### Inspecting measurement system properties

- [`identifier`](measurementsystem-swift.struct/identifier.md) — The measurement system’s BCP 47 identifier.

### Using common measurement systems

- [`measurementSystems`](measurementsystem-swift.struct/measurementsystems.md) — An array of the measurement systems defined by the Unicode Common Locale Data Repository (CLDR).
- [`metric`](measurementsystem-swift.struct/metric.md) — The metric measurement system.
- [`uk`](measurementsystem-swift.struct/uk.md) — The United Kingdom measurement system.
- [`us`](measurementsystem-swift.struct/us.md) — The United States measurement system.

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

### Getting measurement and counting components

- [`currency`](currency-swift.property.md) — The currency used by the locale.
- [`Locale.Currency`](currency-swift.struct.md) — A type that represents the currency system used by a locale, like dollars or euros.
- [`measurementSystem`](measurementsystem-swift.property.md) — The measurement system used by the locale, like metric or the US system.
- [`numberingSystem`](numberingsystem-swift.property.md) — The numbering system used by the locale.
- [`availableNumberingSystems`](availablenumberingsystems.md) — An array containing all the valid numbering systems for the locale.
- [`Locale.NumberingSystem`](numberingsystem-swift.struct.md) — A type that represents the numbering system used in a locale.
