---
title: "showsCompass"
path: /documentation/mapkit/mkmapview/showscompass
url: https://developer.apple.com/documentation/mapkit/mkmapview/showscompass
kind: property
module: MapKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+"
---

# showsCompass

*Instance Property*

A Boolean value that indicates whether the map displays a compass control.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+

```swift
var showsCompass: Bool { get set }
```

## Discussion

Use this property to show or hide a control that lets users change the heading orientation of the map.

## See Also

### Configuring the map display

- [`setCamera(_:animated:)`](setcamera(__animated_)~6ae767.md) — Changes the camera to use for determining the map’s viewing parameters, and optionally animates the change.
- [`camera`](camera.md) — The camera to use for determining the appearance of the map.
- [`showsPitchControl`](showspitchcontrol.md) — A Boolean value that indicates whether the map displays the pitch control.
- [`showsScale`](showsscale.md) — A Boolean value that indicates whether the map shows scale information.
- [`showsZoomControls`](showszoomcontrols.md) — A Boolean value that indicates whether the map displays zoom controls.
- [`showsBuildings`](showsbuildings.md) — A Boolean value that indicates whether the map displays extruded building information on supported map types. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear on the map. *(deprecated)*
- [`showsTraffic`](showstraffic.md) — A Boolean value that indicates whether the map displays traffic information. *(deprecated)*
