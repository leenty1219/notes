---
title: "authorizationStatus()"
path: /documentation/corelocation/cllocationmanager/authorizationstatus()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/authorizationstatus()
kind: method
module: Core Location
platforms: "iOS 4.2+ (deprecated 14.0), iPadOS 4.2+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS 10.7+ (deprecated 11.0), tvOS 9.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 7.0)"
---

# authorizationStatus()

*Type Method*

Returns the app’s authorization status for using location services.

**Availability:** iOS 4.2+ (deprecated 14.0), iPadOS 4.2+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS 10.7+ (deprecated 11.0), tvOS 9.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 7.0)

```swift
class func authorizationStatus() -> CLAuthorizationStatus
```

## Return Value

A value indicating whether the app is authorized to use location services.

## Discussion

The system is guaranteed to call the delegate method with the app’s initial authorization state and all authorization status changes.

The system manages the authorization status of a given app according to several factors. Users must authorize the app to use location services explicitly, and location services must be enabled in Settings > Privacy. See [Choosing the  Location Services Authorization to Request](../../bundleresources/choosing-the-location-services-authorization-to-request.md) for more information.

## See Also

### Methods

- [`startMonitoring(for:)`](startmonitoring(for_)~e7d7cf.md) — Starts monitoring the specified region. *(deprecated)*
- [`stopMonitoring(for:)`](stopmonitoring(for_)~42d6bc.md) — Stops monitoring the specified region. *(deprecated)*
- [`regionMonitoringAvailable()`](regionmonitoringavailable().md) — Returns a Boolean value indicating whether region monitoring is supported on the current device. *(deprecated)*
- [`regionMonitoringEnabled()`](regionmonitoringenabled().md) — Returns a Boolean value indicating whether region monitoring is currently enabled. *(deprecated)*
- [`startMonitoring(for:desiredAccuracy:)`](startmonitoring(for_desiredaccuracy_)~1c2f8c.md) — Starts monitoring the specified region for boundary crossings. *(deprecated)*
- [`requestState(for:)`](requeststate(for_)~da6bce.md) — Retrieves the state of a region asynchronously. *(deprecated)*
- [`startRangingBeacons(in:)`](startrangingbeacons(in_)~e1a88e.md) — Starts the delivery of notifications for the specified beacon region. *(deprecated)*
- [`stopRangingBeacons(in:)`](stoprangingbeacons(in_)~b430e0.md) — Stops the delivery of notifications for the specified beacon region. *(deprecated)*
- [`deferredLocationUpdatesAvailable()`](deferredlocationupdatesavailable().md) — Returns a Boolean value indicating whether the device supports deferred location updates. *(deprecated)*
- [`allowDeferredLocationUpdates(untilTraveled:timeout:)`](allowdeferredlocationupdates(untiltraveled_timeout_)~f204bf.md) — Asks the location manager to defer the delivery of location updates until the specified criteria are met. *(deprecated)*
- [`disallowDeferredLocationUpdates()`](disallowdeferredlocationupdates().md) — Cancels the deferral of location updates for this app. *(deprecated)*
