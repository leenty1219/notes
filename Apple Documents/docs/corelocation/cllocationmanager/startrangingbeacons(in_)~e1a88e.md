---
title: "startRangingBeacons(in:)"
path: /documentation/corelocation/cllocationmanager/startrangingbeacons(in:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/startrangingbeacons(in:)
kind: method
module: Core Location
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 14.0+ (deprecated 14.0), macOS 11.0+ (deprecated 11.0)"
---

# startRangingBeacons(in:)

*Instance Method*

Starts the delivery of notifications for the specified beacon region.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 14.0+ (deprecated 14.0), macOS 11.0+ (deprecated 11.0)

```swift
func startRangingBeacons(in region: CLBeaconRegion)
```

## Parameters

- `region`: The region object that defines the identifying information for the targeted beacons. The number of beacons represented by this region object depends on which identifier values you use to initialize it. Beacons must match all of the identifiers you specify. This method copies the region information it needs from the object you provide.

## Mentioned in

- [Determining the proximity to an iBeacon device](../determining-the-proximity-to-an-ibeacon-device.md)

## Discussion

Once registered, the location manager reports any encountered beacons to its delegate by calling the [`locationManager(_:didRangeBeacons:in:)`](../cllocationmanagerdelegate/locationmanager(__didrangebeacons_in_)~7fc967.md) method. If there is an error registering the specified beacon region, the location manager calls its delegate’s [`locationManager(_:rangingBeaconsDidFailFor:withError:)`](../cllocationmanagerdelegate/locationmanager(__rangingbeaconsdidfailfor_witherror_)~f17e67.md) method and provides the appropriate error information.

## See Also

### Methods

- [`startMonitoring(for:)`](startmonitoring(for_)~e7d7cf.md) — Starts monitoring the specified region. *(deprecated)*
- [`stopMonitoring(for:)`](stopmonitoring(for_)~42d6bc.md) — Stops monitoring the specified region. *(deprecated)*
- [`regionMonitoringAvailable()`](regionmonitoringavailable().md) — Returns a Boolean value indicating whether region monitoring is supported on the current device. *(deprecated)*
- [`regionMonitoringEnabled()`](regionmonitoringenabled().md) — Returns a Boolean value indicating whether region monitoring is currently enabled. *(deprecated)*
- [`authorizationStatus()`](authorizationstatus().md) — Returns the app’s authorization status for using location services. *(deprecated)*
- [`startMonitoring(for:desiredAccuracy:)`](startmonitoring(for_desiredaccuracy_)~1c2f8c.md) — Starts monitoring the specified region for boundary crossings. *(deprecated)*
- [`requestState(for:)`](requeststate(for_)~da6bce.md) — Retrieves the state of a region asynchronously. *(deprecated)*
- [`stopRangingBeacons(in:)`](stoprangingbeacons(in_)~b430e0.md) — Stops the delivery of notifications for the specified beacon region. *(deprecated)*
- [`deferredLocationUpdatesAvailable()`](deferredlocationupdatesavailable().md) — Returns a Boolean value indicating whether the device supports deferred location updates. *(deprecated)*
- [`allowDeferredLocationUpdates(untilTraveled:timeout:)`](allowdeferredlocationupdates(untiltraveled_timeout_)~f204bf.md) — Asks the location manager to defer the delivery of location updates until the specified criteria are met. *(deprecated)*
- [`disallowDeferredLocationUpdates()`](disallowdeferredlocationupdates().md) — Cancels the deferral of location updates for this app. *(deprecated)*
