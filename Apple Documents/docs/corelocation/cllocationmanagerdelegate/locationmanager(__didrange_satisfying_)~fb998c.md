---
title: "locationManager(_:didRange:satisfying:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didrange:satisfying:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didrange:satisfying:)
kind: method
module: Core Location
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# locationManager(_:didRange:satisfying:)

*Instance Method*

Tells the delegate that the location manager detected at least one beacon that satisfies the provided constraint.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
optional func locationManager(_ manager: CLLocationManager, didRange beacons: [CLBeacon], satisfying beaconConstraint: CLBeaconIdentityConstraint)
```

## Parameters

- `manager`: The [`CLLocationManager`](../cllocationmanager.md) that corresponds to this delegate.
- `beacons`: An array of [`CLBeacon`](../clbeacon.md) objects.
- `beaconConstraint`: The [`CLBeaconIdentityConstraint`](../clbeaconidentityconstraint.md) that describes the characteristics of the beacons the location manager is looking for.

## See Also

### Receiving beacon-related updates

- [`locationManager(_:didFailRangingFor:error:)`](locationmanager(__didfailrangingfor_error_)~a7b065.md) — Tells the delegate that the location manager couldn’t detect any beacons that satisfy the provided constraint.
- [`locationManager(_:didRangeBeacons:in:)`](locationmanager(__didrangebeacons_in_)~7fc967.md) — Tells the delegate that one or more beacons are in range. *(deprecated)*
- [`locationManager(_:rangingBeaconsDidFailFor:withError:)`](locationmanager(__rangingbeaconsdidfailfor_witherror_)~f17e67.md) — Tells the delegate that an error occurred while gathering ranging information for a set of beacons. *(deprecated)*
