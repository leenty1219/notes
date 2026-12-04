---
title: "headingAvailable()"
path: /documentation/corelocation/cllocationmanager/headingavailable()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/headingavailable()
kind: method
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, visionOS 1.0+, watchOS 2.0+"
---

# headingAvailable()

*Type Method*

Returns a Boolean value indicating whether the location manager is able to generate heading-related events.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, visionOS 1.0+, watchOS 2.0+

```swift
class func headingAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if heading data is available; [`false`](../../swift/false.md) if it is not.

## Mentioned in

- [Configuring your app to use location services](../configuring-your-app-to-use-location-services.md)

## Discussion

Heading data may not be available on all iOS-based devices. You should check the value returned by this method before asking the location manager to deliver heading-related events.

## See Also

### Determining the availability of services

- [`significantLocationChangeMonitoringAvailable()`](significantlocationchangemonitoringavailable().md) — Returns a Boolean value indicating whether the significant-change location service is available on the device.
- [`isAuthorizedForWidgetUpdates`](isauthorizedforwidgetupdates.md) — A Boolean value that indicates whether a widget is eligible to receive location updates.
- [`accuracyAuthorization`](accuracyauthorization.md) — A value that indicates the level of location accuracy the app has permission to use.
- [`isMonitoringAvailable(for:)`](ismonitoringavailable(for_)~d03878.md) — Returns a Boolean value indicating whether the device supports region monitoring using the specified class.
- [`isRangingAvailable()`](israngingavailable().md) — Returns a Boolean value indicating whether the device supports ranging of beacons that use the iBeacon protocol.
- [`locationServicesEnabled()`](locationservicesenabled().md) — Returns a Boolean value indicating whether location services are enabled on the device.
