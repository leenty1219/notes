---
title: "showsZoomControls"
path: /documentation/mapkit/mkmapview/showszoomcontrols
url: https://developer.apple.com/documentation/mapkit/mkmapview/showszoomcontrols
kind: property
module: MapKit
platforms: "Mac Catalyst 13.0+, macOS 10.9+"
---

# showsZoomControls

*Instance Property*

A Boolean value that indicates whether the map displays zoom controls.

**Availability:** Mac Catalyst 13.0+, macOS 10.9+

```swift
var showsZoomControls: Bool { get set }
```

## Discussion

In macOS, use this property to show or hide the controls that let users change the zoom level of the map.

## See Also

### Configuring the map display

- [`setCamera(_:animated:)`](setcamera(__animated_)~6ae767.md) — Changes the camera to use for determining the map’s viewing parameters, and optionally animates the change.
- [`camera`](camera.md) — The camera to use for determining the appearance of the map.
- [`showsCompass`](showscompass.md) — A Boolean value that indicates whether the map displays a compass control.
- [`showsPitchControl`](showspitchcontrol.md) — A Boolean value that indicates whether the map displays the pitch control.
- [`showsScale`](showsscale.md) — A Boolean value that indicates whether the map shows scale information.
- [`showsBuildings`](showsbuildings.md) — A Boolean value that indicates whether the map displays extruded building information on supported map types. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear on the map. *(deprecated)*
- [`showsTraffic`](showstraffic.md) — A Boolean value that indicates whether the map displays traffic information. *(deprecated)*
