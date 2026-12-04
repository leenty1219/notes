---
title: "locationManager(_:didFailRangingFor:error:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didfailrangingfor:error:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didfailrangingfor:error:)
kind: method
module: Core Location
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# locationManager(_:didFailRangingFor:error:)

*Instance Method*

Tells the delegate that the location manager couldn’t detect any beacons that satisfy the provided constraint.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
optional func locationManager(_ manager: CLLocationManager, didFailRangingFor beaconConstraint: CLBeaconIdentityConstraint, error: any Error)
```

## Parameters

- `manager`: The [`CLLocationManager`](../cllocationmanager.md) that corresponds to this delegate.
- `beaconConstraint`: The [`CLBeaconIdentityConstraint`](../clbeaconidentityconstraint.md) that describes the characteristics of the beacons the location manager is looking for.
- `error`: An [`NSError`](../../foundation/nserror.md) object that describes the error.

## See Also

### Receiving beacon-related updates

- [`locationManager(_:didRange:satisfying:)`](locationmanager(__didrange_satisfying_)~fb998c.md) — Tells the delegate that the location manager detected at least one beacon that satisfies the provided constraint.
- [`locationManager(_:didRangeBeacons:in:)`](locationmanager(__didrangebeacons_in_)~7fc967.md) — Tells the delegate that one or more beacons are in range. *(deprecated)*
- [`locationManager(_:rangingBeaconsDidFailFor:withError:)`](locationmanager(__rangingbeaconsdidfailfor_witherror_)~f17e67.md) — Tells the delegate that an error occurred while gathering ranging information for a set of beacons. *(deprecated)*
