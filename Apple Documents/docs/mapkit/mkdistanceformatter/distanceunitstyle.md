---
title: "MKDistanceFormatter.DistanceUnitStyle"
path: /documentation/mapkit/mkdistanceformatter/distanceunitstyle
url: https://developer.apple.com/documentation/mapkit/mkdistanceformatter/distanceunitstyle
kind: enum
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# MKDistanceFormatter.DistanceUnitStyle

*Enumeration*

Constants that indicate the format style to use for strings.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
enum DistanceUnitStyle
```

## Topics

### Constants

- [`MKDistanceFormatter.DistanceUnitStyle.default`](distanceunitstyle/default.md) — Bases the determination to abbreviate on the current locale and user language settings.
- [`MKDistanceFormatter.DistanceUnitStyle.abbreviated`](distanceunitstyle/abbreviated.md) — Abbreviates units.
- [`MKDistanceFormatter.DistanceUnitStyle.full`](distanceunitstyle/full.md) — Spells out units in full.
- [`MKDistanceFormatter.DistanceUnitStyle.default`](distanceunitstyle/default.md) — Bases the determination to abbreviate on the current locale and user language settings.
- [`MKDistanceFormatter.DistanceUnitStyle.abbreviated`](distanceunitstyle/abbreviated.md) — Abbreviates units.
- [`MKDistanceFormatter.DistanceUnitStyle.full`](distanceunitstyle/full.md) — Spells out units in full.

### Initializers

- [`init(rawValue:)`](distanceunitstyle/init(rawvalue_)~856649.md)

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
- [`MKDistanceFormatter.Units`](units-swift.enum.md) — Constants that reflect the type of units to use in the string.
- [`unitStyle`](unitstyle.md) — The preferred style for units.
