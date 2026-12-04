---
title: "showsBuildings"
path: /documentation/mapkit/mkmapsnapshotter/options/showsbuildings
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/options/showsbuildings
kind: property
module: MapKit
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# showsBuildings

*Instance Property*

A Boolean that indicates whether the map displays extruded building information.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var showsBuildings: Bool { get set }
```

## Discussion

When you set this property to [`true`](../../../swift/true.md) and the camera has a pitch angle greater than 0, the map extrudes buildings so that they appear to extend above the map plane, creating a 3D effect. You need to set the [`mapType`](maptype.md) property must to [`MKMapType.standard`](../../mkmaptype/standard.md) for the map to display extruded buildings. The default value of this property is [`true`](../../../swift/true.md).

## See Also

### Configuring the map data

- [`preferredConfiguration`](preferredconfiguration.md) — The map configuration style to use for snapshots.
- [`mapType`](maptype.md) — The map’s visual style. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear in the snapshot. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
