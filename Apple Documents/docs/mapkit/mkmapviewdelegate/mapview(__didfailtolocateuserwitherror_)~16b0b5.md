---
title: "mapView(_:didFailToLocateUserWithError:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:didfailtolocateuserwitherror:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:didfailtolocateuserwitherror:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapView(_:didFailToLocateUserWithError:)

*Instance Method*

Tells the delegate when an attempt to locate the user’s location fails.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, didFailToLocateUserWithError error: any Error)
```

## Parameters

- `mapView`: The map view that’s tracking the user’s location.
- `error`: An error object containing the reason why location tracking fails.

## See Also

### Tracking the user’s location

- [`mapViewWillStartLocatingUser(_:)`](mapviewwillstartlocatinguser(__)~0331b1.md) — Tells the delegate that the map view is about to start tracking the user’s location.
- [`mapViewDidStopLocatingUser(_:)`](mapviewdidstoplocatinguser(__)~c4063d.md) — Tells the delegate when the map view stops tracking the user’s location.
- [`mapView(_:didUpdate:)`](mapview(__didupdate_)~ca9656.md) — Tells the delegate when the map view updates the user’s location.
- [`mapView(_:didChange:animated:)`](mapview(__didchange_animated_)~1ff054.md) — Tells the delegate when the user-tracking mode changes.
