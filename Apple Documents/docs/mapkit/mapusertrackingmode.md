---
title: "MapUserTrackingMode"
path: /documentation/mapkit/mapusertrackingmode
url: https://developer.apple.com/documentation/mapkit/mapusertrackingmode
kind: enum
module: MapKit
platforms: "iOS 14.0+ (deprecated 17.0), iPadOS 14.0+ (deprecated 17.0), Mac Catalyst 14.0+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), tvOS 14.0+ (deprecated 17.0), visionOS, watchOS 7.0+ (deprecated 10.0)"
---

# MapUserTrackingMode

*Enumeration*

The modes available for user tracking.

**Availability:** iOS 14.0+ (deprecated 17.0), iPadOS 14.0+ (deprecated 17.0), Mac Catalyst 14.0+ (deprecated 17.0), macOS 11.0+ (deprecated 14.0), tvOS 14.0+ (deprecated 17.0), visionOS, watchOS 7.0+ (deprecated 10.0)

```swift
enum MapUserTrackingMode
```

## Topics

### Setting the user tracking mode

- [`MapUserTrackingMode.none`](mapusertrackingmode/none.md) — The map doesn’t update based on the person’s location. *(deprecated)*
- [`MapUserTrackingMode.follow`](mapusertrackingmode/follow.md) — The map updates by following a person’s location. *(deprecated)*
- [`MapUserTrackingMode.followWithHeading`](mapusertrackingmode/followwithheading.md) — The map updates by following the person’s heading.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
