---
title: "regionMonitoringEnabled()"
path: /documentation/corelocation/cllocationmanager/regionmonitoringenabled()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/regionmonitoringenabled()
kind: method
module: Core Location
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), macOS 10.8+ (deprecated 10.10), visionOS 1.0+ (deprecated 1.0)"
---

# regionMonitoringEnabled()

*Type Method*

Returns a Boolean value indicating whether region monitoring is currently enabled.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 4.0+ (deprecated 6.0), macOS 10.8+ (deprecated 10.10), visionOS 1.0+ (deprecated 1.0)

```swift
class func regionMonitoringEnabled() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if region monitoring is available and is currently enabled; [`false`](../../swift/false.md) if it is unavailable or not enabled.

## Discussion

In iOS, the user can enable or disable location services (including region monitoring) using the controls in Settings > Location Services.

You should check the return value of this method before starting region monitoring updates to determine whether the user currently allows location services to be used at all. If this method returns [`false`](../../swift/false.md) and you start region monitoring updates anyway, the Core Location framework prompts the user to confirm asking whether location services should be reenabled.

This method does not check to see if region monitoring capabilities are actually supported by the device. Therefore, you should also check the return value of the [`regionMonitoringAvailable()`](regionmonitoringavailable().md) class method before attempting to start region monitoring services.

## See Also

### Methods

- [`startMonitoring(for:)`](startmonitoring(for_)~e7d7cf.md) — Starts monitoring the specified region. *(deprecated)*
- [`stopMonitoring(for:)`](stopmonitoring(for_)~42d6bc.md) — Stops monitoring the specified region. *(deprecated)*
- [`regionMonitoringAvailable()`](regionmonitoringavailable().md) — Returns a Boolean value indicating whether region monitoring is supported on the current device. *(deprecated)*
- [`authorizationStatus()`](authorizationstatus().md) — Returns the app’s authorization status for using location services. *(deprecated)*
- [`startMonitoring(for:desiredAccuracy:)`](startmonitoring(for_desiredaccuracy_)~1c2f8c.md) — Starts monitoring the specified region for boundary crossings. *(deprecated)*
- [`requestState(for:)`](requeststate(for_)~da6bce.md) — Retrieves the state of a region asynchronously. *(deprecated)*
- [`startRangingBeacons(in:)`](startrangingbeacons(in_)~e1a88e.md) — Starts the delivery of notifications for the specified beacon region. *(deprecated)*
- [`stopRangingBeacons(in:)`](stoprangingbeacons(in_)~b430e0.md) — Stops the delivery of notifications for the specified beacon region. *(deprecated)*
- [`deferredLocationUpdatesAvailable()`](deferredlocationupdatesavailable().md) — Returns a Boolean value indicating whether the device supports deferred location updates. *(deprecated)*
- [`allowDeferredLocationUpdates(untilTraveled:timeout:)`](allowdeferredlocationupdates(untiltraveled_timeout_)~f204bf.md) — Asks the location manager to defer the delivery of location updates until the specified criteria are met. *(deprecated)*
- [`disallowDeferredLocationUpdates()`](disallowdeferredlocationupdates().md) — Cancels the deferral of location updates for this app. *(deprecated)*
