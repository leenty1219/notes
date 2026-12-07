---
title: "showsTraffic"
path: /documentation/mapkit/mkmapview/showstraffic
url: https://developer.apple.com/documentation/mapkit/mkmapview/showstraffic
kind: property
module: MapKit
platforms: "iOS 9.0+ (deprecated 27.2), iPadOS 9.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.11+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# showsTraffic

*Instance Property*

A Boolean value that indicates whether the map displays traffic information.

**Availability:** iOS 9.0+ (deprecated 27.2), iPadOS 9.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.11+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var showsTraffic: Bool { get set }
```

## Discussion

The [`mapType`](maptype.md) property must be set to [`MKMapType.standard`](../mkmaptype/standard.md) or [`MKMapType.hybrid`](../mkmaptype/hybrid.md) for traffic information to be shown. The default value of this property is [`false`](../../swift/false.md).

## See Also

### Configuring the map display

- [`setCamera(_:animated:)`](setcamera(__animated_)~6ae767.md) — Changes the camera to use for determining the map’s viewing parameters, and optionally animates the change.
- [`camera`](camera.md) — The camera to use for determining the appearance of the map.
- [`showsCompass`](showscompass.md) — A Boolean value that indicates whether the map displays a compass control.
- [`showsPitchControl`](showspitchcontrol.md) — A Boolean value that indicates whether the map displays the pitch control.
- [`showsScale`](showsscale.md) — A Boolean value that indicates whether the map shows scale information.
- [`showsZoomControls`](showszoomcontrols.md) — A Boolean value that indicates whether the map displays zoom controls.
- [`showsBuildings`](showsbuildings.md) — A Boolean value that indicates whether the map displays extruded building information on supported map types. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear on the map. *(deprecated)*
