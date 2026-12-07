---
title: "setCamera(_:animated:)"
path: /documentation/mapkit/mkmapview/setcamera(_:animated:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/setcamera(_:animated:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# setCamera(_:animated:)

*Instance Method*

Changes the camera to use for determining the map’s viewing parameters, and optionally animates the change.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func setCamera(_ camera: MKMapCamera, animated: Bool)
```

## Parameters

- `camera`: The camera object containing the viewing angle information. This parameter can’t be `nil`.
- `animated`: Specify [`true`](../../swift/true.md) if you want the map view to animate the change in viewing angle, or [`false`](../../swift/false.md) if you want the map to reflect the changes without animations.

## See Also

### Configuring the map display

- [`camera`](camera.md) — The camera to use for determining the appearance of the map.
- [`showsCompass`](showscompass.md) — A Boolean value that indicates whether the map displays a compass control.
- [`showsPitchControl`](showspitchcontrol.md) — A Boolean value that indicates whether the map displays the pitch control.
- [`showsScale`](showsscale.md) — A Boolean value that indicates whether the map shows scale information.
- [`showsZoomControls`](showszoomcontrols.md) — A Boolean value that indicates whether the map displays zoom controls.
- [`showsBuildings`](showsbuildings.md) — A Boolean value that indicates whether the map displays extruded building information on supported map types. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear on the map. *(deprecated)*
- [`showsTraffic`](showstraffic.md) — A Boolean value that indicates whether the map displays traffic information. *(deprecated)*
