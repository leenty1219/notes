---
title: "startMonitoring(for:desiredAccuracy:)"
path: /documentation/corelocation/cllocationmanager/startmonitoring(for:desiredaccuracy:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/startmonitoring(for:desiredaccuracy:)
kind: method
module: Core Location
platforms: "macOS 10.15+ (deprecated 10.15)"
---

# startMonitoring(for:desiredAccuracy:)

*Instance Method*

Starts monitoring the specified region for boundary crossings.

**Availability:** macOS 10.15+ (deprecated 10.15)

```swift
func startMonitoring(for region: CLRegion, desiredAccuracy accuracy: CLLocationAccuracy)
```

## Parameters

- `region`: The region object that defines the boundary to monitor. This parameter must not be `nil`.
- `accuracy`: The distance past the border (measured in meters) at which to generate notifications. You can use this value to prevent the delivery of multiple notifications when the user is close to the border’s edge.

## Discussion

You must call this method separately for each region you want to monitor. If an existing region with the same identifier is already being monitored by the app, the old region is replaced by the new one. The regions you add using this method are shared by all location manager objects in your app and stored in the [`monitoredRegions`](monitoredregions.md) property.

If you begin monitoring a region and your app is subsequently terminated, the system automatically relaunches it into the background if the region boundary is crossed. In such a case, the options dictionary passed to the [`application(_:didFinishLaunchingWithOptions:)`](../../uikit/uiapplicationdelegate/application(__didfinishlaunchingwithoptions_)~05aa94.md) method of your app delegate contains the key [`location`](../../uikit/uiapplication/launchoptionskey/location.md) to indicate that your app was launched because of a location-related event. In addition, creating a new location manager and assigning a delegate results in the delivery of the corresponding region messages. The newly created location manager’s [`location`](location.md) property also contains the current location even if location services are not enabled.

Region events are delivered to the [`locationManager(_:didEnterRegion:)`](../cllocationmanagerdelegate/locationmanager(__didenterregion_)~60b1fa.md) and [`locationManager(_:didExitRegion:)`](../cllocationmanagerdelegate/locationmanager(__didexitregion_)~3192a8.md) methods of your delegate. If there is an error, the location manager calls the [`locationManager(_:monitoringDidFailFor:withError:)`](../cllocationmanagerdelegate/locationmanager(__monitoringdidfailfor_witherror_)~41c05c.md) method of your delegate instead.

## See Also

### Methods

- [`startMonitoring(for:)`](startmonitoring(for_)~e7d7cf.md) — Starts monitoring the specified region. *(deprecated)*
- [`stopMonitoring(for:)`](stopmonitoring(for_)~42d6bc.md) — Stops monitoring the specified region. *(deprecated)*
- [`regionMonitoringAvailable()`](regionmonitoringavailable().md) — Returns a Boolean value indicating whether region monitoring is supported on the current device. *(deprecated)*
- [`regionMonitoringEnabled()`](regionmonitoringenabled().md) — Returns a Boolean value indicating whether region monitoring is currently enabled. *(deprecated)*
- [`authorizationStatus()`](authorizationstatus().md) — Returns the app’s authorization status for using location services. *(deprecated)*
- [`requestState(for:)`](requeststate(for_)~da6bce.md) — Retrieves the state of a region asynchronously. *(deprecated)*
- [`startRangingBeacons(in:)`](startrangingbeacons(in_)~e1a88e.md) — Starts the delivery of notifications for the specified beacon region. *(deprecated)*
- [`stopRangingBeacons(in:)`](stoprangingbeacons(in_)~b430e0.md) — Stops the delivery of notifications for the specified beacon region. *(deprecated)*
- [`deferredLocationUpdatesAvailable()`](deferredlocationupdatesavailable().md) — Returns a Boolean value indicating whether the device supports deferred location updates. *(deprecated)*
- [`allowDeferredLocationUpdates(untilTraveled:timeout:)`](allowdeferredlocationupdates(untiltraveled_timeout_)~f204bf.md) — Asks the location manager to defer the delivery of location updates until the specified criteria are met. *(deprecated)*
- [`disallowDeferredLocationUpdates()`](disallowdeferredlocationupdates().md) — Cancels the deferral of location updates for this app. *(deprecated)*
