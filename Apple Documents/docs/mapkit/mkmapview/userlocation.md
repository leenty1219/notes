---
title: "userLocation"
path: /documentation/mapkit/mkmapview/userlocation
url: https://developer.apple.com/documentation/mapkit/mkmapview/userlocation
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# userLocation

*Instance Property*

The annotation object that represents the user’s location.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var userLocation: MKUserLocation { get }
```

## See Also

### Displaying the user’s location

- [Converting a user’s location to a descriptive placemark](../converting-a-user-s-location-to-a-descriptive-placemark.md) — Transform the user’s location that displays on a map into an informative textual description by reverse geocoding.
- [`showsUserLocation`](showsuserlocation.md) — A Boolean value that indicates whether the map tries to display the user’s location.
- [`isUserLocationVisible`](isuserlocationvisible.md) — A Boolean value that indicates whether the user’s location is visible in the map view.
- [`userTrackingMode`](usertrackingmode.md) — The mode to use for tracking the user’s location.
- [`setUserTrackingMode(_:animated:)`](setusertrackingmode(__animated_)~9b3b19.md) — Sets the mode to use for tracking the user’s location, with optional animation.
- [`MKUserTrackingMode`](../mkusertrackingmode.md) — The mode to use for tracking the user’s location on the map.
