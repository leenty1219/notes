---
title: "locationManager(_:monitoringDidFailFor:withError:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:monitoringdidfailfor:witherror:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:monitoringdidfailfor:witherror:)
kind: method
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+"
---

# locationManager(_:monitoringDidFailFor:withError:)

*Instance Method*

Tells the delegate that a region monitoring error occurred.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+

```swift
optional func locationManager(_ manager: CLLocationManager, monitoringDidFailFor region: CLRegion?, withError error: any Error)
```

## Parameters

- `manager`: The location manager object reporting the event.
- `region`: The region for which the error occurred.
- `error`: An error object containing the error code that indicates why region monitoring failed.

## Discussion

If an error occurs while trying to monitor a given region, the location manager sends this message to its delegate. Region monitoring might fail because the region itself cannot be monitored or because there was a more general failure in configuring the region monitoring service.

Although implementation of this method is optional, it is recommended that you implement it if you use region monitoring in your application.

## See Also

### Related documentation

- [`locationManager(_:didFailWithError:)`](locationmanager(__didfailwitherror_)~74d263.md) — Tells the delegate that the location manager was unable to retrieve a location value.
