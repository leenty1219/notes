---
title: "significantLocationChangeMonitoringAvailable()"
path: /documentation/corelocation/cllocationmanager/significantlocationchangemonitoringavailable()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/significantlocationchangemonitoringavailable()
kind: method
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, visionOS 1.0+"
---

# significantLocationChangeMonitoringAvailable()

*Type Method*

Returns a Boolean value indicating whether the significant-change location service is available on the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, visionOS 1.0+

```swift
class func significantLocationChangeMonitoringAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if location change monitoring is available; [`false`](../../swift/false.md) if it is not.

## Discussion

This method indicates whether the device is able to report updates based on significant location changes only. This capability provides tremendous power savings for apps that want to track a user’s approximate location and don’t need highly accurate position information.

## See Also

### Determining the availability of services

- [`headingAvailable()`](headingavailable().md) — Returns a Boolean value indicating whether the location manager is able to generate heading-related events.
- [`isAuthorizedForWidgetUpdates`](isauthorizedforwidgetupdates.md) — A Boolean value that indicates whether a widget is eligible to receive location updates.
- [`accuracyAuthorization`](accuracyauthorization.md) — A value that indicates the level of location accuracy the app has permission to use.
- [`isMonitoringAvailable(for:)`](ismonitoringavailable(for_)~d03878.md) — Returns a Boolean value indicating whether the device supports region monitoring using the specified class.
- [`isRangingAvailable()`](israngingavailable().md) — Returns a Boolean value indicating whether the device supports ranging of beacons that use the iBeacon protocol.
- [`locationServicesEnabled()`](locationservicesenabled().md) — Returns a Boolean value indicating whether location services are enabled on the device.
