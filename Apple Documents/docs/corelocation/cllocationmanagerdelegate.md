---
title: "CLLocationManagerDelegate"
path: /documentation/corelocation/cllocationmanagerdelegate
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate
kind: protocol
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLLocationManagerDelegate

*Protocol*

The methods you use to receive events from an associated location-manager object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol CLLocationManagerDelegate : NSObjectProtocol
```

## Overview

The location manager calls its delegate’s methods to report location-related events to your app. Implement this protocol in an app-specific object and use the methods to update your app. For example, you might use the current location to update the user’s position on a map or you might return search results relevant only to the user’s current location.

> **Important**
>
>  Always implement the methods for handling any potential failures in addition to the methods for receiving location-related data.

Assign your delegate object to the [`delegate`](cllocationmanager/delegate.md) property of the [`CLLocationManager`](cllocationmanager.md) object before starting any services. Core Location may report a cached value to your delegate immediately after you start the service, followed by a more current value later. Check the time stamp of any data objects you receive before using them.

Core Location calls the methods of your delegate object on the runloop from the thread on which you initialized [`CLLocationManager`](cllocationmanager.md). That thread must itself have an active run loop, like the one found in your app’s main thread.

## Topics

### Responding to authorization changes

- [`locationManagerDidChangeAuthorization(_:)`](cllocationmanagerdelegate/locationmanagerdidchangeauthorization(__)~8b29bd.md) — Tells the delegate when the app creates the location manager and when the authorization status changes.
- [`locationManager(_:didChangeAuthorization:)`](cllocationmanagerdelegate/locationmanager(__didchangeauthorization_)~540dbe.md) — Tells the delegate its authorization status when the app creates the location manager and when the authorization status changes. *(deprecated)*

### Handling errors

- [`locationManager(_:didFailWithError:)`](cllocationmanagerdelegate/locationmanager(__didfailwitherror_)~74d263.md) — Tells the delegate that the location manager was unable to retrieve a location value.

### Receiving location updates

- [`locationManager(_:didUpdateLocations:)`](cllocationmanagerdelegate/locationmanager(__didupdatelocations_)~49f315.md) — Tells the delegate that new location data is available.
- [`locationManager(_:didUpdateTo:from:)`](cllocationmanagerdelegate/locationmanager(__didupdateto_from_)~4d4352.md) — Tells the delegate that a new location value is available. *(deprecated)*
- [`locationManager(_:didFinishDeferredUpdatesWithError:)`](cllocationmanagerdelegate/locationmanager(__didfinishdeferredupdateswitherror_)~44a25d.md) — Tells the delegate that updates will no longer be deferred.

### Pausing location updates

- [`locationManagerDidPauseLocationUpdates(_:)`](cllocationmanagerdelegate/locationmanagerdidpauselocationupdates(__)~6f2d5e.md) — Tells the delegate that location updates were paused.
- [`locationManagerDidResumeLocationUpdates(_:)`](cllocationmanagerdelegate/locationmanagerdidresumelocationupdates(__)~7199e0.md) — Tells the delegate that the delivery of location updates has resumed.

### Receiving visit updates

- [`locationManager(_:didVisit:)`](cllocationmanagerdelegate/locationmanager(__didvisit_)~600255.md) — Tells the delegate that a new visit-related event was received.

### Receiving heading updates

- [`locationManager(_:didUpdateHeading:)`](cllocationmanagerdelegate/locationmanager(__didupdateheading_)~81112b.md) — Tells the delegate that the location manager received updated heading information.
- [`locationManagerShouldDisplayHeadingCalibration(_:)`](cllocationmanagerdelegate/locationmanagershoulddisplayheadingcalibration(__)~6c3197.md) — Asks the delegate whether the heading calibration alert should be displayed.

### Receiving region-related updates

- [`locationManager(_:didEnterRegion:)`](cllocationmanagerdelegate/locationmanager(__didenterregion_)~60b1fa.md) — Tells the delegate that the user entered the specified region.
- [`locationManager(_:didExitRegion:)`](cllocationmanagerdelegate/locationmanager(__didexitregion_)~3192a8.md) — Tells the delegate that the user left the specified region.
- [`locationManager(_:didDetermineState:for:)`](cllocationmanagerdelegate/locationmanager(__diddeterminestate_for_)~07b5f2.md) — Tells the delegate about the state of the specified region.
- [`locationManager(_:monitoringDidFailFor:withError:)`](cllocationmanagerdelegate/locationmanager(__monitoringdidfailfor_witherror_)~41c05c.md) — Tells the delegate that a region monitoring error occurred.
- [`locationManager(_:didStartMonitoringFor:)`](cllocationmanagerdelegate/locationmanager(__didstartmonitoringfor_)~a4aa1c.md) — Tells the delegate that a new region is being monitored.
- [`CLRegionState`](clregionstate.md) — Constants that reflect the relationship of the current location to the region boundaries.

### Receiving beacon-related updates

- [`locationManager(_:didRange:satisfying:)`](cllocationmanagerdelegate/locationmanager(__didrange_satisfying_)~fb998c.md) — Tells the delegate that the location manager detected at least one beacon that satisfies the provided constraint.
- [`locationManager(_:didFailRangingFor:error:)`](cllocationmanagerdelegate/locationmanager(__didfailrangingfor_error_)~a7b065.md) — Tells the delegate that the location manager couldn’t detect any beacons that satisfy the provided constraint.
- [`locationManager(_:didRangeBeacons:in:)`](cllocationmanagerdelegate/locationmanager(__didrangebeacons_in_)~7fc967.md) — Tells the delegate that one or more beacons are in range. *(deprecated)*
- [`locationManager(_:rangingBeaconsDidFailFor:withError:)`](cllocationmanagerdelegate/locationmanager(__rangingbeaconsdidfailfor_witherror_)~f17e67.md) — Tells the delegate that an error occurred while gathering ranging information for a set of beacons. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Receiving data from location services

- [`delegate`](cllocationmanager/delegate.md) — The delegate object to receive update events.
