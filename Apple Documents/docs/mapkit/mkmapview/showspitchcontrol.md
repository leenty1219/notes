---
title: "showsPitchControl"
path: /documentation/mapkit/mkmapview/showspitchcontrol
url: https://developer.apple.com/documentation/mapkit/mkmapview/showspitchcontrol
kind: property
module: MapKit
platforms: "Mac Catalyst 14.0+, macOS 11.0+"
---

# showsPitchControl

*Instance Property*

A Boolean value that indicates whether the map displays the pitch control.

**Availability:** Mac Catalyst 14.0+, macOS 11.0+

```swift
var showsPitchControl: Bool { get set }
```

## See Also

### Configuring the map display

- [`setCamera(_:animated:)`](setcamera(__animated_)~6ae767.md) — Changes the camera to use for determining the map’s viewing parameters, and optionally animates the change.
- [`camera`](camera.md) — The camera to use for determining the appearance of the map.
- [`showsCompass`](showscompass.md) — A Boolean value that indicates whether the map displays a compass control.
- [`showsScale`](showsscale.md) — A Boolean value that indicates whether the map shows scale information.
- [`showsZoomControls`](showszoomcontrols.md) — A Boolean value that indicates whether the map displays zoom controls.
- [`showsBuildings`](showsbuildings.md) — A Boolean value that indicates whether the map displays extruded building information on supported map types. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear on the map. *(deprecated)*
- [`showsTraffic`](showstraffic.md) — A Boolean value that indicates whether the map displays traffic information. *(deprecated)*
