---
title: "MapSelectable"
path: /documentation/mapkit/mapselectable
url: https://developer.apple.com/documentation/mapkit/mapselectable
kind: protocol
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapSelectable

*Protocol*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
protocol MapSelectable : Hashable
```

## Topics

### Initializers

- [`init(_:)`](mapselectable/init(__)~00a2b9.md)

### Instance Properties

- [`feature`](mapselectable/feature.md)

## Relationships

### Inherits From

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

### Conforming Types

- [`MapSelection`](mapselection.md) — A value representing a selected feature on a map.

## See Also

### Map features

- [`MapFeature`](mapfeature.md) — A tappable map feature.
- [`MapSelection`](mapselection.md) — A value representing a selected feature on a map.
