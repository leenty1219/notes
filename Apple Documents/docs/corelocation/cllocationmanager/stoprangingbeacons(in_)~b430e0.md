---
title: "stopRangingBeacons(in:)"
path: /documentation/corelocation/cllocationmanager/stoprangingbeacons(in:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/stoprangingbeacons(in:)
kind: method
module: Core Location
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 14.0+ (deprecated 14.0), macOS 11.0+ (deprecated 11.0)"
---

# stopRangingBeacons(in:)

*Instance Method*

Stops the delivery of notifications for the specified beacon region.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 14.0+ (deprecated 14.0), macOS 11.0+ (deprecated 11.0)

```swift
func stopRangingBeacons(in region: CLBeaconRegion)
```

## Parameters

- `region`: The region that identifies the beacons. The object you specify need not be the exact same object that you registered but the beacon attributes should be the same.

## See Also

### Methods

- [`startMonitoring(for:)`](startmonitoring(for_)~e7d7cf.md) — Starts monitoring the specified region. *(deprecated)*
- [`stopMonitoring(for:)`](stopmonitoring(for_)~42d6bc.md) — Stops monitoring the specified region. *(deprecated)*
- [`regionMonitoringAvailable()`](regionmonitoringavailable().md) — Returns a Boolean value indicating whether region monitoring is supported on the current device. *(deprecated)*
- [`regionMonitoringEnabled()`](regionmonitoringenabled().md) — Returns a Boolean value indicating whether region monitoring is currently enabled. *(deprecated)*
- [`authorizationStatus()`](authorizationstatus().md) — Returns the app’s authorization status for using location services. *(deprecated)*
- [`startMonitoring(for:desiredAccuracy:)`](startmonitoring(for_desiredaccuracy_)~1c2f8c.md) — Starts monitoring the specified region for boundary crossings. *(deprecated)*
- [`requestState(for:)`](requeststate(for_)~da6bce.md) — Retrieves the state of a region asynchronously. *(deprecated)*
- [`startRangingBeacons(in:)`](startrangingbeacons(in_)~e1a88e.md) — Starts the delivery of notifications for the specified beacon region. *(deprecated)*
- [`deferredLocationUpdatesAvailable()`](deferredlocationupdatesavailable().md) — Returns a Boolean value indicating whether the device supports deferred location updates. *(deprecated)*
- [`allowDeferredLocationUpdates(untilTraveled:timeout:)`](allowdeferredlocationupdates(untiltraveled_timeout_)~f204bf.md) — Asks the location manager to defer the delivery of location updates until the specified criteria are met. *(deprecated)*
- [`disallowDeferredLocationUpdates()`](disallowdeferredlocationupdates().md) — Cancels the deferral of location updates for this app. *(deprecated)*
