---
title: "MKDistanceFormatter.Units"
path: /documentation/mapkit/mkdistanceformatter/units-swift.enum
url: https://developer.apple.com/documentation/mapkit/mkdistanceformatter/units-swift.enum
kind: enum
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# MKDistanceFormatter.Units

*Enumeration*

Constants that reflect the type of units to use in the string.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
enum Units
```

## Topics

### Constants

- [`MKDistanceFormatter.Units.default`](units-swift.enum/default.md) — The format uses the locale information to determine which units to use.
- [`MKDistanceFormatter.Units.metric`](units-swift.enum/metric.md) — The format uses metric units.
- [`MKDistanceFormatter.Units.imperial`](units-swift.enum/imperial.md) — The format uses imperial units.
- [`MKDistanceFormatter.Units.imperialWithYards`](units-swift.enum/imperialwithyards.md) — The format uses imperial units that include measurements in yards.
- [`MKDistanceFormatter.Units.default`](units-swift.enum/default.md) — The format uses the locale information to determine which units to use.
- [`MKDistanceFormatter.Units.metric`](units-swift.enum/metric.md) — The format uses metric units.
- [`MKDistanceFormatter.Units.imperial`](units-swift.enum/imperial.md) — The format uses imperial units.
- [`MKDistanceFormatter.Units.imperialWithYards`](units-swift.enum/imperialwithyards.md) — The format uses imperial units that include measurements in yards.

### Initializers

- [`init(rawValue:)`](units-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Specifying the format

- [`locale`](locale.md) — The locale to use when formatting strings.
- [`units`](units-swift.property.md) — The measuring system — imperial or metric — to use for units.
- [`unitStyle`](unitstyle.md) — The preferred style for units.
- [`MKDistanceFormatter.DistanceUnitStyle`](distanceunitstyle.md) — Constants that indicate the format style to use for strings.
