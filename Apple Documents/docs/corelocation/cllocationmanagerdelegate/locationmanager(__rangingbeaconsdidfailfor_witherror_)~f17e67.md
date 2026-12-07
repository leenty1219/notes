---
title: "locationManager(_:rangingBeaconsDidFailFor:withError:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:rangingbeaconsdidfailfor:witherror:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:rangingbeaconsdidfailfor:witherror:)
kind: method
module: Core Location
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)"
---

# locationManager(_:rangingBeaconsDidFailFor:withError:)

*Instance Method*

Tells the delegate that an error occurred while gathering ranging information for a set of beacons.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.15+ (deprecated 10.15)

```swift
optional func locationManager(_ manager: CLLocationManager, rangingBeaconsDidFailFor region: CLBeaconRegion, withError error: any Error)
```

## Parameters

- `manager`: The location manager object reporting the event.
- `region`: The region object that encountered the error.
- `error`: An error object containing the error code that indicates why ranging failed.

## Discussion

Errors occur most often when registering a beacon region failed. If the region object itself is invalid or if it contains invalid data, the location manager calls this method to report the problem.

## See Also

### Receiving beacon-related updates

- [`locationManager(_:didRange:satisfying:)`](locationmanager(__didrange_satisfying_)~fb998c.md) — Tells the delegate that the location manager detected at least one beacon that satisfies the provided constraint.
- [`locationManager(_:didFailRangingFor:error:)`](locationmanager(__didfailrangingfor_error_)~a7b065.md) — Tells the delegate that the location manager couldn’t detect any beacons that satisfy the provided constraint.
- [`locationManager(_:didRangeBeacons:in:)`](locationmanager(__didrangebeacons_in_)~7fc967.md) — Tells the delegate that one or more beacons are in range. *(deprecated)*
