---
title: "startMonitoring(for:)"
path: /documentation/corelocation/cllocationmanager/startmonitoring(for:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/startmonitoring(for:)
kind: method
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2)"
---

# startMonitoring(for:)

*Instance Method*

Starts monitoring the specified region.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2)

```swift
func startMonitoring(for region: CLRegion)
```

## Parameters

- `region`: The region object that defines the boundary to monitor. This parameter must not be `nil`.

## Mentioned in

- [Determining the proximity to an iBeacon device](../determining-the-proximity-to-an-ibeacon-device.md)
- [Monitoring the user’s proximity to geographic regions](../monitoring-the-user-s-proximity-to-geographic-regions.md)

## Discussion

You must call this method once for each region you want to monitor. If an existing region with the same identifier is already being monitored by the app, the old region is replaced by the new one. The regions you add using this method are shared by all location manager objects in your app and stored in the [`monitoredRegions`](monitoredregions.md) property.

Region events are delivered to the [`locationManager(_:didEnterRegion:)`](../cllocationmanagerdelegate/locationmanager(__didenterregion_)~60b1fa.md) and [`locationManager(_:didExitRegion:)`](../cllocationmanagerdelegate/locationmanager(__didexitregion_)~3192a8.md) methods of your delegate. If there is an error, the location manager calls the [`locationManager(_:monitoringDidFailFor:withError:)`](../cllocationmanagerdelegate/locationmanager(__monitoringdidfailfor_witherror_)~41c05c.md) method of your delegate instead.

An app can register up to 20 regions at a time. In order to report region changes in a timely manner, the region monitoring service requires network connectivity.

In iOS 6, regions with a radius between 1 and 400 meters work better on iPhone 4S or later devices. (In iOS 5, regions with a radius between 1 and 150 meters work better on iPhone 4S and later devices.) On these devices, an app can expect to receive the appropriate region entered or region exited notification within 3 to 5 minutes on average, if not sooner.

If a compatible iPad or iPhone app calls this method when running in visionOS, the method does nothing.

## See Also

### Methods

- [`stopMonitoring(for:)`](stopmonitoring(for_)~42d6bc.md) — Stops monitoring the specified region. *(deprecated)*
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
