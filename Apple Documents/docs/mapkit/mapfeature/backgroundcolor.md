---
title: "backgroundColor"
path: /documentation/mapkit/mapfeature/backgroundcolor
url: https://developer.apple.com/documentation/mapkit/mapfeature/backgroundcolor
kind: property
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# backgroundColor

*Instance Property*

The background color associated with the map feature.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
var backgroundColor: Color? { get }
```

## Discussion

If this feature doesn’t have a background color this property is `nil`.

## See Also

### Accessing the feature’s properties

- [`kind`](kind.md) — The kind of feature represented by the map feature.
- [`MapFeature.FeatureKind`](featurekind.md) — The kind of feature represented by a map feature.
- [`coordinate`](coordinate.md) — The coordinate of the map feature.
- [`title`](title.md) — The title of the map feature.
- [`image`](image.md) — An image associated with the map feature.
- [`pointOfInterestCategory`](pointofinterestcategory.md) — The point of interest category of the map feature.
