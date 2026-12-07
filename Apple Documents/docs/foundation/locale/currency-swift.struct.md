---
title: "Locale.Currency"
path: /documentation/foundation/locale/currency-swift.struct
url: https://developer.apple.com/documentation/foundation/locale/currency-swift.struct
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Locale.Currency

*Structure*

A type that represents the currency system used by a locale, like dollars or euros.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct Currency
```

## Topics

### Creating a currency instance

- [`init(_:)`](currency-swift.struct/init(__)~00a2b9.md) — Creates a currency instance from a BCP 47 identifier.
- [`init(stringLiteral:)`](currency-swift.struct/init(stringliteral_)~548cd7.md) — Creates a currency instance from a BCP 47 identifier as a string literal.

### Examining currency properties

- [`identifier`](currency-swift.struct/identifier.md) — The currency’s identifier.
- [`isISOCurrency`](currency-swift.struct/isisocurrency.md) — A Boolean value that indicates whether the currency is in the list of ISO-defined currencies.

### Using common currencies

- [`isoCurrencies`](currency-swift.struct/isocurrencies.md) — An array containing currencies defined by the currency codes in ISO-4217.
- [`unknown`](currency-swift.struct/unknown.md) — A representation of an “unknown” currency, for use with transactions that don’t involve any currency.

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
- [`measurementSystem`](measurementsystem-swift.property.md) — The measurement system used by the locale, like metric or the US system.
- [`Locale.MeasurementSystem`](measurementsystem-swift.struct.md) — A type that represents the measurement system used by a locale, like metric or the US system.
- [`numberingSystem`](numberingsystem-swift.property.md) — The numbering system used by the locale.
- [`availableNumberingSystems`](availablenumberingsystems.md) — An array containing all the valid numbering systems for the locale.
- [`Locale.NumberingSystem`](numberingsystem-swift.struct.md) — A type that represents the numbering system used in a locale.
