---
title: "mapViewDidStopLocatingUser(_:)"
path: /documentation/mapkit/mkmapviewdelegate/mapviewdidstoplocatinguser(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapviewdidstoplocatinguser(_:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapViewDidStopLocatingUser(_:)

*Instance Method*

Tells the delegate when the map view stops tracking the user’s location.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapViewDidStopLocatingUser(_ mapView: MKMapView)
```

## Parameters

- `mapView`: The map view that stops tracking the user’s location.

## Discussion

The map view calls this method when the value of the [`showsUserLocation`](../mkmapview/showsuserlocation.md) property changes to [`false`](../../swift/false.md).

## See Also

### Tracking the user’s location

- [`mapViewWillStartLocatingUser(_:)`](mapviewwillstartlocatinguser(__)~0331b1.md) — Tells the delegate that the map view is about to start tracking the user’s location.
- [`mapView(_:didUpdate:)`](mapview(__didupdate_)~ca9656.md) — Tells the delegate when the map view updates the user’s location.
- [`mapView(_:didFailToLocateUserWithError:)`](mapview(__didfailtolocateuserwitherror_)~16b0b5.md) — Tells the delegate when an attempt to locate the user’s location fails.
- [`mapView(_:didChange:animated:)`](mapview(__didchange_animated_)~1ff054.md) — Tells the delegate when the user-tracking mode changes.
