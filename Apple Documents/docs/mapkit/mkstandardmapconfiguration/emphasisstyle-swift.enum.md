---
title: "MKStandardMapConfiguration.EmphasisStyle"
path: /documentation/mapkit/mkstandardmapconfiguration/emphasisstyle-swift.enum
url: https://developer.apple.com/documentation/mapkit/mkstandardmapconfiguration/emphasisstyle-swift.enum
kind: enum
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# MKStandardMapConfiguration.EmphasisStyle

*Enumeration*

Values that control how the framework emphasizes map features.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum EmphasisStyle
```

## Topics

### Controlling the map’s emphasis

- [`MKStandardMapConfiguration.EmphasisStyle.default`](emphasisstyle-swift.enum/default.md) — The default level of emphasis.
- [`MKStandardMapConfiguration.EmphasisStyle.muted`](emphasisstyle-swift.enum/muted.md) — The muted level of emphasis.
- [`MKStandardMapConfiguration.EmphasisStyle.default`](emphasisstyle-swift.enum/default.md) — The default level of emphasis.
- [`MKStandardMapConfiguration.EmphasisStyle.muted`](emphasisstyle-swift.enum/muted.md) — The muted level of emphasis.

### Initializers

- [`init(rawValue:)`](emphasisstyle-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a standard map configuration

- [`init()`](init().md) — Creates a new standard map configuration.
- [`init(elevationStyle:)`](init(elevationstyle_)~752126.md) — Creates a new standard map configuration with the specified elevation style.
- [`init(elevationStyle:emphasisStyle:)`](init(elevationstyle_emphasisstyle_)~aa3f16.md) — Creates a standard map configuration with the specified elevation and emphasis styles.
- [`init(emphasisStyle:)`](init(emphasisstyle_)~58ff59.md) — Creates a standard map configuration with the specified emphasis style.
- [`MKMapConfiguration.ElevationStyle`](../mkmapconfiguration/elevationstyle-swift.enum.md) — Values that control the map’s elevation style.
