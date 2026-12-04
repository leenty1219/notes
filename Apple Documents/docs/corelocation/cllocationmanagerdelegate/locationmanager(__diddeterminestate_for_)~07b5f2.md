---
title: "locationManager(_:didDetermineState:for:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:diddeterminestate:for:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:diddeterminestate:for:)
kind: method
module: Core Location
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+"
---

# locationManager(_:didDetermineState:for:)

*Instance Method*

Tells the delegate about the state of the specified region.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.10+

```swift
optional func locationManager(_ manager: CLLocationManager, didDetermineState state: CLRegionState, for region: CLRegion)
```

## Parameters

- `manager`: The location manager object reporting the event.
- `state`: The state of the specified region. For a list of possible values, see the [`CLRegionState`](../clregionstate.md) type.
- `region`: The region whose state was determined.

## Discussion

The location manager calls this method whenever there is a boundary transition for a region. It calls this method in addition to calling the  [`locationManager(_:didEnterRegion:)`](locationmanager(__didenterregion_)~60b1fa.md) and [`locationManager(_:didExitRegion:)`](locationmanager(__didexitregion_)~3192a8.md) methods. The location manager also calls this method in response to a call to its [`requestState(for:)`](../cllocationmanager/requeststate(for_)~da6bce.md) method, which runs asynchronously.

## See Also

### Receiving region-related updates

- [`locationManager(_:didEnterRegion:)`](locationmanager(__didenterregion_)~60b1fa.md) — Tells the delegate that the user entered the specified region.
- [`locationManager(_:didExitRegion:)`](locationmanager(__didexitregion_)~3192a8.md) — Tells the delegate that the user left the specified region.
- [`locationManager(_:monitoringDidFailFor:withError:)`](locationmanager(__monitoringdidfailfor_witherror_)~41c05c.md) — Tells the delegate that a region monitoring error occurred.
- [`locationManager(_:didStartMonitoringFor:)`](locationmanager(__didstartmonitoringfor_)~a4aa1c.md) — Tells the delegate that a new region is being monitored.
- [`CLRegionState`](../clregionstate.md) — Constants that reflect the relationship of the current location to the region boundaries.
