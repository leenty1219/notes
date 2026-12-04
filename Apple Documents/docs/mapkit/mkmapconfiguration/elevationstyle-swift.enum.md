---
title: "MKMapConfiguration.ElevationStyle"
path: /documentation/mapkit/mkmapconfiguration/elevationstyle-swift.enum
url: https://developer.apple.com/documentation/mapkit/mkmapconfiguration/elevationstyle-swift.enum
kind: enum
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# MKMapConfiguration.ElevationStyle

*Enumeration*

Values that control the map’s elevation style.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum ElevationStyle
```

## Topics

### Constants

- [`MKMapConfiguration.ElevationStyle.flat`](elevationstyle-swift.enum/flat.md) — The value that represents the flat map elevation style.
- [`MKMapConfiguration.ElevationStyle.realistic`](elevationstyle-swift.enum/realistic.md) — The value that represents a map elevation style with realistic ground contours.

### Initializers

- [`init(rawValue:)`](elevationstyle-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a hybrid map configuration

- [`init()`](../mkhybridmapconfiguration/init().md) — Creates a new hybrid map configuration.
- [`init(elevationStyle:)`](../mkhybridmapconfiguration/init(elevationstyle_)~752126.md) — Creates a new hybrid map configuration with the specified elevation style.
