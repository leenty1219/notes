---
title: "hybrid(elevation:pointsOfInterest:showsTraffic:)"
path: /documentation/mapkit/mapstyle/hybrid(elevation:pointsofinterest:showstraffic:)
url: https://developer.apple.com/documentation/mapkit/mapstyle/hybrid(elevation:pointsofinterest:showstraffic:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# hybrid(elevation:pointsOfInterest:showsTraffic:)

*Type Method*

Creates a hybrid map style that includes the elevation, point of interest, and traffic characteristics you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func hybrid(elevation: MapStyle.Elevation = .automatic, pointsOfInterest: PointOfInterestCategories = .all, showsTraffic: Bool = false) -> MapStyle
```

## Parameters

- `elevation`: One of the [`MapStyle.Elevation`](elevation.md) values that determines whether the map renders elevation.
- `pointsOfInterest`: A collection of [`PointOfInterestCategories`](../pointofinterestcategories.md) that the map displays.
- `showsTraffic`: A Boolean value that indicates whether the map displays traffic.

## Return Value

A [`MapStyle`](../mapstyle.md) with the configuration you specified.

## Discussion

> **Note**
>
>  In watchOS, depending on rendering calculations, MapKit may render the map using the Standard map style rather than requested Hybrid or Imagery styles.

## See Also

### Creating map styles

- [`imagery(elevation:)`](imagery(elevation_)~6d8482.md) — Creates a map style based on satellite imagery with the elevation characteristics you specify.
- [`standard(elevation:emphasis:pointsOfInterest:showsTraffic:)`](standard(elevation_emphasis_pointsofinterest_showstraffic_)~2ba0f7.md) — Creates a standard map style that includes the elevation, point of interest, and traffic characteristics you specify.
- [`MapStyle.Elevation`](elevation.md) — Values you use to determine whether a map renders elevation.
- [`MapStyle.StandardEmphasis`](standardemphasis.md) — Values that control how the framework emphasizes map features.
