---
title: "locationManager(_:didRangeBeacons:in:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didrangebeacons:in:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didrangebeacons:in:)
kind: method
module: Core Location
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)"
---

# locationManager(_:didRangeBeacons:in:)

*Instance Method*

Tells the delegate that one or more beacons are in range.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)

```swift
optional func locationManager(_ manager: CLLocationManager, didRangeBeacons beacons: [CLBeacon], in region: CLBeaconRegion)
```

## Parameters

- `manager`: The location manager object reporting the event.
- `beacons`: An array of [`CLBeacon`](../clbeacon.md) objects representing the beacons currently in range. If `beacons` is empty, you can assume that no beacons matching the specified region are in range. When a specific beacon is no longer in `beacons`, that beacon is no longer received by the device. You can use the information in the [`CLBeacon`](../clbeacon.md) objects to determine the range of each beacon and its identifying information.
- `region`: The region object containing the parameters that were used to locate the beacons.

## Mentioned in

- [Determining the proximity to an iBeacon device](../determining-the-proximity-to-an-ibeacon-device.md)

## Discussion

The location manager calls this method when a new set of beacons becomes available in the specified region or when a beacon goes out of range. The location manager also calls this method when the range of a beacon changes; for example, when a beacon gets closer.

## See Also

### Receiving beacon-related updates

- [`locationManager(_:didRange:satisfying:)`](locationmanager(__didrange_satisfying_)~fb998c.md) — Tells the delegate that the location manager detected at least one beacon that satisfies the provided constraint.
- [`locationManager(_:didFailRangingFor:error:)`](locationmanager(__didfailrangingfor_error_)~a7b065.md) — Tells the delegate that the location manager couldn’t detect any beacons that satisfy the provided constraint.
- [`locationManager(_:rangingBeaconsDidFailFor:withError:)`](locationmanager(__rangingbeaconsdidfailfor_witherror_)~f17e67.md) — Tells the delegate that an error occurred while gathering ranging information for a set of beacons. *(deprecated)*
