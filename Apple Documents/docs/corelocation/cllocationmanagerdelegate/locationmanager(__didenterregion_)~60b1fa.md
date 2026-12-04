---
title: "locationManager(_:didEnterRegion:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didenterregion:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didenterregion:)
kind: method
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+"
---

# locationManager(_:didEnterRegion:)

*Instance Method*

Tells the delegate that the user entered the specified region.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+

```swift
optional func locationManager(_ manager: CLLocationManager, didEnterRegion region: CLRegion)
```

## Parameters

- `manager`: The location manager object reporting the event.
- `region`: An object containing information about the region that was entered.

## Mentioned in

- [Determining the proximity to an iBeacon device](../determining-the-proximity-to-an-ibeacon-device.md)

## Discussion

Because regions are a shared application resource, every active location manager object delivers this message to its associated delegate. It doesn’t matter which location manager actually registered the specified region. If multiple location managers share a delegate object, that delegate receives the message multiple times.

The region object provided may not be the same one that was registered. As a result, you should never perform pointer-level comparisons to determine equality. Instead, use the region’s identifier string to determine if your delegate should respond.

## See Also

### Receiving region-related updates

- [`locationManager(_:didExitRegion:)`](locationmanager(__didexitregion_)~3192a8.md) — Tells the delegate that the user left the specified region.
- [`locationManager(_:didDetermineState:for:)`](locationmanager(__diddeterminestate_for_)~07b5f2.md) — Tells the delegate about the state of the specified region.
- [`locationManager(_:monitoringDidFailFor:withError:)`](locationmanager(__monitoringdidfailfor_witherror_)~41c05c.md) — Tells the delegate that a region monitoring error occurred.
- [`locationManager(_:didStartMonitoringFor:)`](locationmanager(__didstartmonitoringfor_)~a4aa1c.md) — Tells the delegate that a new region is being monitored.
- [`CLRegionState`](../clregionstate.md) — Constants that reflect the relationship of the current location to the region boundaries.
