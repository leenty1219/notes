---
title: "MapFeature"
path: /documentation/mapkit/mapfeature
url: https://developer.apple.com/documentation/mapkit/mapfeature
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapFeature

*Structure*

A tappable map feature.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct MapFeature
```

## Overview

Tappable map features can include single points of interest, such as hotels and restaurants, a territory, or a physical map feature such as an ocean, basin, river, or mountain range.

## Topics

### Accessing the feature’s properties

- [`kind`](mapfeature/kind.md) — The kind of feature represented by the map feature.
- [`MapFeature.FeatureKind`](mapfeature/featurekind.md) — The kind of feature represented by a map feature.
- [`coordinate`](mapfeature/coordinate.md) — The coordinate of the map feature.
- [`title`](mapfeature/title.md) — The title of the map feature.
- [`backgroundColor`](mapfeature/backgroundcolor.md) — The background color associated with the map feature.
- [`image`](mapfeature/image.md) — An image associated with the map feature.
- [`pointOfInterestCategory`](mapfeature/pointofinterestcategory.md) — The point of interest category of the map feature.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Map features

- [`MapSelection`](mapselection.md) — A value representing a selected feature on a map.
- [`MapSelectable`](mapselectable.md)
