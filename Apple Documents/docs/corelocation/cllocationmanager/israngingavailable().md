---
title: "isRangingAvailable()"
path: /documentation/corelocation/cllocationmanager/israngingavailable()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/israngingavailable()
kind: method
module: Core Location
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# isRangingAvailable()

*Type Method*

Returns a Boolean value indicating whether the device supports ranging of beacons that use the iBeacon protocol.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
class func isRangingAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the device supports ranging or [`false`](../../swift/false.md) if it does not.

## See Also

### Determining the availability of services

- [`significantLocationChangeMonitoringAvailable()`](significantlocationchangemonitoringavailable().md) — Returns a Boolean value indicating whether the significant-change location service is available on the device.
- [`headingAvailable()`](headingavailable().md) — Returns a Boolean value indicating whether the location manager is able to generate heading-related events.
- [`isAuthorizedForWidgetUpdates`](isauthorizedforwidgetupdates.md) — A Boolean value that indicates whether a widget is eligible to receive location updates.
- [`accuracyAuthorization`](accuracyauthorization.md) — A value that indicates the level of location accuracy the app has permission to use.
- [`isMonitoringAvailable(for:)`](ismonitoringavailable(for_)~d03878.md) — Returns a Boolean value indicating whether the device supports region monitoring using the specified class.
- [`locationServicesEnabled()`](locationservicesenabled().md) — Returns a Boolean value indicating whether location services are enabled on the device.
