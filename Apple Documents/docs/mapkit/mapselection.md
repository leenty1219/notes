---
title: "MapSelection"
path: /documentation/mapkit/mapselection
url: https://developer.apple.com/documentation/mapkit/mapselection
kind: struct
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MapSelection

*Structure*

A value representing a selected feature on a map.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct MapSelection<SelectionValue> where SelectionValue : Hashable
```

## Topics

### Creating a map selection

- [`init(_:)`](mapselection/init(__)~00a2b9.md) — Creates a map selection with a tag.

### Getting the properties

- [`value`](mapselection/value.md) — The selection of the given tag value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MapSelectable`](mapselectable.md)

## See Also

### Map features

- [`MapFeature`](mapfeature.md) — A tappable map feature.
- [`MapSelectable`](mapselectable.md)
