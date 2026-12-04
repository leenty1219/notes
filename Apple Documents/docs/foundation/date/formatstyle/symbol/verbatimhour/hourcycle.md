---
title: "Date.FormatStyle.Symbol.VerbatimHour.HourCycle"
path: /documentation/foundation/date/formatstyle/symbol/verbatimhour/hourcycle
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/verbatimhour/hourcycle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.FormatStyle.Symbol.VerbatimHour.HourCycle

*Structure*

A type that specifies the start of a clock representation for the format of a hour.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct HourCycle
```

## Topics

### Modifying a Verbatim Hour HourCycle

- [`oneBased`](hourcycle/onebased.md) — A hour cycle that indicates a clock that starts at one.
- [`zeroBased`](hourcycle/zerobased.md) — A hour cycle that indicates a clock that starts at zero.

### Comparing Verbatim Hour Clock HourCycles

- [`==(_:_:)`](../../../==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.

## Relationships

### Conforms To

- [`Decodable`](../../../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Structures

- [`Date.FormatStyle.Symbol.VerbatimHour.Clock`](clock.md) — A type that specifies a clock representation for the format of an hour.
