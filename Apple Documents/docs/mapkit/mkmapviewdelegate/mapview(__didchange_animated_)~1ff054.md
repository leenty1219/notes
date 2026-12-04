---
title: "mapView(_:didChange:animated:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:didchange:animated:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:didchange:animated:)
kind: method
module: MapKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.2+, visionOS 1.0+"
---

# mapView(_:didChange:animated:)

*Instance Method*

Tells the delegate when the user-tracking mode changes.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, didChange mode: MKUserTrackingMode, animated: Bool)
```

## Parameters

- `mapView`: The map view where the user-tracking mode changes.
- `mode`: The mode to use for tracking the user’s location.
- `animated`: If [`true`](../../swift/true.md), the map animates the change from the current mode to the new mode; otherwise, the map doesn’t animate the change. This parameter affects only tracking-mode changes. The map animates all changes to the user’s location and heading.

## See Also

### Related Documentation

- [`setUserTrackingMode(_:animated:)`](../mkmapview/setusertrackingmode(__animated_)~9b3b19.md) — Sets the mode to use for tracking the user’s location, with optional animation.

### Tracking the user’s location

- [`mapViewWillStartLocatingUser(_:)`](mapviewwillstartlocatinguser(__)~0331b1.md) — Tells the delegate that the map view is about to start tracking the user’s location.
- [`mapViewDidStopLocatingUser(_:)`](mapviewdidstoplocatinguser(__)~c4063d.md) — Tells the delegate when the map view stops tracking the user’s location.
- [`mapView(_:didUpdate:)`](mapview(__didupdate_)~ca9656.md) — Tells the delegate when the map view updates the user’s location.
- [`mapView(_:didFailToLocateUserWithError:)`](mapview(__didfailtolocateuserwitherror_)~16b0b5.md) — Tells the delegate when an attempt to locate the user’s location fails.
