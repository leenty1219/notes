---
title: "stopMonitoring(for:)"
path: /documentation/corelocation/cllocationmanager/stopmonitoring(for:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/stopmonitoring(for:)
kind: method
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2)"
---

# stopMonitoring(for:)

*Instance Method*

Stops monitoring the specified region.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2)

```swift
func stopMonitoring(for region: CLRegion)
```

## Parameters

- `region`: The region object currently being monitored. This parameter must not be `nil`.

## Discussion

If the specified region object is not currently being monitored, this method has no effect. If a compatible iPad or iPhone app calls this method when running in visionOS, the method does nothing.

## See Also

### Methods

- [`startMonitoring(for:)`](startmonitoring(for_)~e7d7cf.md) — Starts monitoring the specified region. *(deprecated)*
- [`regionMonitoringAvailable()`](regionmonitoringavailable().md) — Returns a Boolean value indicating whether region monitoring is supported on the current device. *(deprecated)*
- [`regionMonitoringEnabled()`](regionmonitoringenabled().md) — Returns a Boolean value indicating whether region monitoring is currently enabled. *(deprecated)*
- [`authorizationStatus()`](authorizationstatus().md) — Returns the app’s authorization status for using location services. *(deprecated)*
- [`startMonitoring(for:desiredAccuracy:)`](startmonitoring(for_desiredaccuracy_)~1c2f8c.md) — Starts monitoring the specified region for boundary crossings. *(deprecated)*
- [`requestState(for:)`](requeststate(for_)~da6bce.md) — Retrieves the state of a region asynchronously. *(deprecated)*
- [`startRangingBeacons(in:)`](startrangingbeacons(in_)~e1a88e.md) — Starts the delivery of notifications for the specified beacon region. *(deprecated)*
- [`stopRangingBeacons(in:)`](stoprangingbeacons(in_)~b430e0.md) — Stops the delivery of notifications for the specified beacon region. *(deprecated)*
- [`deferredLocationUpdatesAvailable()`](deferredlocationupdatesavailable().md) — Returns a Boolean value indicating whether the device supports deferred location updates. *(deprecated)*
- [`allowDeferredLocationUpdates(untilTraveled:timeout:)`](allowdeferredlocationupdates(untiltraveled_timeout_)~f204bf.md) — Asks the location manager to defer the delivery of location updates until the specified criteria are met. *(deprecated)*
- [`disallowDeferredLocationUpdates()`](disallowdeferredlocationupdates().md) — Cancels the deferral of location updates for this app. *(deprecated)*
