---
title: "CLRegionState"
path: /documentation/corelocation/clregionstate
url: https://developer.apple.com/documentation/corelocation/clregionstate
kind: enum
module: Core Location
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+"
---

# CLRegionState

*Enumeration*

Constants that reflect the relationship of the current location to the region boundaries.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+

```swift
@frozen enum CLRegionState
```

## Topics

### Region States

- [`CLRegionState.unknown`](clregionstate/unknown.md) — It is unknown whether the location is inside or outside of the region.
- [`CLRegionState.inside`](clregionstate/inside.md) — The location is inside of the given region.
- [`CLRegionState.outside`](clregionstate/outside.md) — The location is outside of the given region.

### Initializers

- [`init(rawValue:)`](clregionstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Receiving region-related updates

- [`locationManager(_:didEnterRegion:)`](cllocationmanagerdelegate/locationmanager(__didenterregion_)~60b1fa.md) — Tells the delegate that the user entered the specified region.
- [`locationManager(_:didExitRegion:)`](cllocationmanagerdelegate/locationmanager(__didexitregion_)~3192a8.md) — Tells the delegate that the user left the specified region.
- [`locationManager(_:didDetermineState:for:)`](cllocationmanagerdelegate/locationmanager(__diddeterminestate_for_)~07b5f2.md) — Tells the delegate about the state of the specified region.
- [`locationManager(_:monitoringDidFailFor:withError:)`](cllocationmanagerdelegate/locationmanager(__monitoringdidfailfor_witherror_)~41c05c.md) — Tells the delegate that a region monitoring error occurred.
- [`locationManager(_:didStartMonitoringFor:)`](cllocationmanagerdelegate/locationmanager(__didstartmonitoringfor_)~a4aa1c.md) — Tells the delegate that a new region is being monitored.
