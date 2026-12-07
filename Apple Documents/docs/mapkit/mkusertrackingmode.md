---
title: "MKUserTrackingMode"
path: /documentation/mapkit/mkusertrackingmode
url: https://developer.apple.com/documentation/mapkit/mkusertrackingmode
kind: enum
module: MapKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.2+, visionOS 1.0+"
---

# MKUserTrackingMode

*Enumeration*

The mode to use for tracking the user’s location on the map.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.2+, visionOS 1.0+

```swift
enum MKUserTrackingMode
```

## Topics

### Constants

- [`MKUserTrackingMode.none`](mkusertrackingmode/none.md) — The map doesn’t follow the user’s location.
- [`MKUserTrackingMode.follow`](mkusertrackingmode/follow.md) — The map follows the user location.
- [`MKUserTrackingMode.followWithHeading`](mkusertrackingmode/followwithheading.md) — The map follows the user’s location and rotates when the heading changes.

### Initializers

- [`init(rawValue:)`](mkusertrackingmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Displaying the user’s location

- [Converting a user’s location to a descriptive placemark](converting-a-user-s-location-to-a-descriptive-placemark.md) — Transform the user’s location that displays on a map into an informative textual description by reverse geocoding.
- [`showsUserLocation`](mkmapview/showsuserlocation.md) — A Boolean value that indicates whether the map tries to display the user’s location.
- [`isUserLocationVisible`](mkmapview/isuserlocationvisible.md) — A Boolean value that indicates whether the user’s location is visible in the map view.
- [`userLocation`](mkmapview/userlocation.md) — The annotation object that represents the user’s location.
- [`userTrackingMode`](mkmapview/usertrackingmode.md) — The mode to use for tracking the user’s location.
- [`setUserTrackingMode(_:animated:)`](mkmapview/setusertrackingmode(__animated_)~9b3b19.md) — Sets the mode to use for tracking the user’s location, with optional animation.
