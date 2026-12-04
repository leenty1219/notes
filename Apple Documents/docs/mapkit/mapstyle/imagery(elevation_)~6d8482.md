---
title: "imagery(elevation:)"
path: /documentation/mapkit/mapstyle/imagery(elevation:)
url: https://developer.apple.com/documentation/mapkit/mapstyle/imagery(elevation:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# imagery(elevation:)

*Type Method*

Creates a map style based on satellite imagery with the elevation characteristics you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func imagery(elevation: MapStyle.Elevation = .automatic) -> MapStyle
```

## Parameters

- `elevation`: One of the [`MapStyle.Elevation`](elevation.md) values that determines how the map renders elevation.

## Return Value

A [`MapStyle`](../mapstyle.md) with the elevation style you specified.

## Discussion

> **Note**
>
>  In watchOS, depending on rendering calculations, MapKit may render the map using the Standard map style rather than requested Hybrid or Imagery styles.

## See Also

### Creating map styles

- [`hybrid(elevation:pointsOfInterest:showsTraffic:)`](hybrid(elevation_pointsofinterest_showstraffic_)~89bade.md) — Creates a hybrid map style that includes the elevation, point of interest, and traffic characteristics you specify.
- [`standard(elevation:emphasis:pointsOfInterest:showsTraffic:)`](standard(elevation_emphasis_pointsofinterest_showstraffic_)~2ba0f7.md) — Creates a standard map style that includes the elevation, point of interest, and traffic characteristics you specify.
- [`MapStyle.Elevation`](elevation.md) — Values you use to determine whether a map renders elevation.
- [`MapStyle.StandardEmphasis`](standardemphasis.md) — Values that control how the framework emphasizes map features.
