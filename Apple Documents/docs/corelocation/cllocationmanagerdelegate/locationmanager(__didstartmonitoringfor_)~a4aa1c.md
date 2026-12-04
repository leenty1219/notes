---
title: "locationManager(_:didStartMonitoringFor:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didstartmonitoringfor:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didstartmonitoringfor:)
kind: method
module: Core Location
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+"
---

# locationManager(_:didStartMonitoringFor:)

*Instance Method*

Tells the delegate that a new region is being monitored.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+

```swift
optional func locationManager(_ manager: CLLocationManager, didStartMonitoringFor region: CLRegion)
```

## Parameters

- `manager`: The location manager object reporting the event.
- `region`: The region that is being monitored.

## See Also

### Receiving region-related updates

- [`locationManager(_:didEnterRegion:)`](locationmanager(__didenterregion_)~60b1fa.md) — Tells the delegate that the user entered the specified region.
- [`locationManager(_:didExitRegion:)`](locationmanager(__didexitregion_)~3192a8.md) — Tells the delegate that the user left the specified region.
- [`locationManager(_:didDetermineState:for:)`](locationmanager(__diddeterminestate_for_)~07b5f2.md) — Tells the delegate about the state of the specified region.
- [`locationManager(_:monitoringDidFailFor:withError:)`](locationmanager(__monitoringdidfailfor_witherror_)~41c05c.md) — Tells the delegate that a region monitoring error occurred.
- [`CLRegionState`](../clregionstate.md) — Constants that reflect the relationship of the current location to the region boundaries.
