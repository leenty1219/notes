---
title: "init(mapView:)"
path: /documentation/mapkit/mkusertrackingbutton/init(mapview:)
url: https://developer.apple.com/documentation/mapkit/mkusertrackingbutton/init(mapview:)
kind: init
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# init(mapView:)

*Initializer*

Initializes the button with the map view that it should control.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
convenience init(mapView: MKMapView?)
```

## Parameters

- `mapView`: The mapView to associate with the button. Taps on the button change the appearance of this map view.

## Return Value

An initialized [`MKUserTrackingButton`](../mkusertrackingbutton.md) object.
