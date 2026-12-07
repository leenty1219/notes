---
title: "locationManager(_:didVisit:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didvisit:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didvisit:)
kind: method
module: Core Location
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# locationManager(_:didVisit:)

*Instance Method*

Tells the delegate that a new visit-related event was received.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
optional func locationManager(_ manager: CLLocationManager, didVisit visit: CLVisit)
```

## Parameters

- `manager`: The location manager object reporting the event.
- `visit`: The visit object that contains the information about the event.

## Discussion

The location manager calls this method whenever it has new visit event to report to your app.
