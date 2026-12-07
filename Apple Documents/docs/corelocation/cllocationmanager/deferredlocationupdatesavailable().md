---
title: "deferredLocationUpdatesAvailable()"
path: /documentation/corelocation/cllocationmanager/deferredlocationupdatesavailable()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/deferredlocationupdatesavailable()
kind: method
module: Core Location
platforms: "iOS 6.0+ (deprecated 13.0), iPadOS 6.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15)"
---

# deferredLocationUpdatesAvailable()

*Type Method*

Returns a Boolean value indicating whether the device supports deferred location updates.

**Availability:** iOS 6.0+ (deprecated 13.0), iPadOS 6.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15)

```swift
class func deferredLocationUpdatesAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the device supports deferred location updates or [`false`](../../swift/false.md) if it does not.

## Discussion

Deferred location updates are a way for the location manager to avoid frequently waking up a background app to deliver location changes. Normally, when an app wants location updates in the background, the app must be woken up whenever a new event arrives. Waking up the app consumes power, which in some situations might be wasted if the app cannot do anything with the location information other than log it and go back to sleep anyway. Deferring location updates gives you the ability to wait until a time when your app can do something useful with the data and then process the updates all at once.

Deferred location updates require the presence of GPS hardware and may not be supported on all iOS devices.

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
- [`stopRangingBeacons(in:)`](stoprangingbeacons(in_)~b430e0.md) — Stops the delivery of notifications for the specified beacon region. *(deprecated)*
- [`allowDeferredLocationUpdates(untilTraveled:timeout:)`](allowdeferredlocationupdates(untiltraveled_timeout_)~f204bf.md) — Asks the location manager to defer the delivery of location updates until the specified criteria are met. *(deprecated)*
- [`disallowDeferredLocationUpdates()`](disallowdeferredlocationupdates().md) — Cancels the deferral of location updates for this app. *(deprecated)*
