---
title: "rangedRegions"
path: /documentation/corelocation/cllocationmanager/rangedregions
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/rangedregions
kind: property
module: Core Location
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.15+ (deprecated 10.15)"
---

# rangedRegions

*Instance Property*

The set of regions currently being tracked using ranging.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 14.0+ (deprecated 14.0), macOS 10.15+ (deprecated 10.15)

```swift
var rangedRegions: Set<CLRegion> { get }
```

## Discussion

The objects in the set are instances of the [`CLBeaconRegion`](../clbeaconregion.md) class.

## Topics

### Related documentation

- [`startRangingBeacons(in:)`](startrangingbeacons(in_)~e1a88e.md) — Starts the delivery of notifications for the specified beacon region. *(deprecated)*

## See Also

### Properties

- [`headingAvailable`](headingavailable-swift.property.md) — A Boolean value indicating whether the location manager is able to generate heading-related events. *(deprecated)*
- [`locationServicesEnabled`](locationservicesenabled-swift.property.md) — A Boolean value indicating whether location services are enabled on the device. *(deprecated)*
- [`purpose`](purpose.md) — An app-provided string that describes the reason for using location services. *(deprecated)*
