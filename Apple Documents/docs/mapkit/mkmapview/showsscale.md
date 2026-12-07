---
title: "showsScale"
path: /documentation/mapkit/mkmapview/showsscale
url: https://developer.apple.com/documentation/mapkit/mkmapview/showsscale
kind: property
module: MapKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# showsScale

*Instance Property*

A Boolean value that indicates whether the map shows scale information.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var showsScale: Bool { get set }
```

## Discussion

The default value of this property is [`false`](../../swift/false.md).

## See Also

### Configuring the map display

- [`setCamera(_:animated:)`](setcamera(__animated_)~6ae767.md) — Changes the camera to use for determining the map’s viewing parameters, and optionally animates the change.
- [`camera`](camera.md) — The camera to use for determining the appearance of the map.
- [`showsCompass`](showscompass.md) — A Boolean value that indicates whether the map displays a compass control.
- [`showsPitchControl`](showspitchcontrol.md) — A Boolean value that indicates whether the map displays the pitch control.
- [`showsZoomControls`](showszoomcontrols.md) — A Boolean value that indicates whether the map displays zoom controls.
- [`showsBuildings`](showsbuildings.md) — A Boolean value that indicates whether the map displays extruded building information on supported map types. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear on the map. *(deprecated)*
- [`showsTraffic`](showstraffic.md) — A Boolean value that indicates whether the map displays traffic information. *(deprecated)*
