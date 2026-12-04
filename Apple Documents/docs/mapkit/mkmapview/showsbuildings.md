---
title: "showsBuildings"
path: /documentation/mapkit/mkmapview/showsbuildings
url: https://developer.apple.com/documentation/mapkit/mkmapview/showsbuildings
kind: property
module: MapKit
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# showsBuildings

*Instance Property*

A Boolean value that indicates whether the map displays extruded building information on supported map types.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var showsBuildings: Bool { get set }
```

## Discussion

> **Note**
>
>  In iOS 16 and macOS 13, and later, when overlay content is present, this property has no effect and the map renders buildings and trees as transparent. This enables content to be clearly visible while preserving the context of the surroundings.

When this property is [`true`](../../swift/true.md) and the camera has a pitch angle greater than zero, the map extrudes buildings so that they extend above the map plane, creating a 3D effect. The default value of this property is [`true`](../../swift/true.md).

To display extruded buildings, set the [`mapType`](maptype.md) property to [`MKMapType.standard`](../mkmaptype/standard.md) or [`MKMapType.mutedStandard`](../mkmaptype/mutedstandard.md).

## See Also

### Configuring the map display

- [`setCamera(_:animated:)`](setcamera(__animated_)~6ae767.md) — Changes the camera to use for determining the map’s viewing parameters, and optionally animates the change.
- [`camera`](camera.md) — The camera to use for determining the appearance of the map.
- [`showsCompass`](showscompass.md) — A Boolean value that indicates whether the map displays a compass control.
- [`showsPitchControl`](showspitchcontrol.md) — A Boolean value that indicates whether the map displays the pitch control.
- [`showsScale`](showsscale.md) — A Boolean value that indicates whether the map shows scale information.
- [`showsZoomControls`](showszoomcontrols.md) — A Boolean value that indicates whether the map displays zoom controls.
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear on the map. *(deprecated)*
- [`showsTraffic`](showstraffic.md) — A Boolean value that indicates whether the map displays traffic information. *(deprecated)*
