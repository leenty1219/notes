---
title: "stopMonitoringLocationPushes()"
path: /documentation/corelocation/cllocationmanager/stopmonitoringlocationpushes()
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/stopmonitoringlocationpushes()
kind: method
module: Core Location
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+"
---

# stopMonitoringLocationPushes()

*Instance Method*

Stops monitoring for Apple Push Notification service (APNs) location pushes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+

```swift
func stopMonitoringLocationPushes()
```

## Discussion

Call this method to stop the device from monitoring for APNs location pushes. If a compatible iPad or iPhone app calls this method when running in visionOS, the method does nothing.

## See Also

### Monitoring location push notifications

- [`startMonitoringLocationPushes(completion:)`](startmonitoringlocationpushes(completion_)~f80379.md) — Starts monitoring for the delivery of Apple Push Notification service (APNs) location pushes, and provides a device-specific token for sending pushes.
