---
title: "startDeviceMotionUpdates()"
path: /documentation/coremotion/cmheadphonemotionmanager/startdevicemotionupdates()
url: https://developer.apple.com/documentation/coremotion/cmheadphonemotionmanager/startdevicemotionupdates()
kind: method
module: Core Motion
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+"
---

# startDeviceMotionUpdates()

*Instance Method*

Starts device-motion updates.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+

```swift
func startDeviceMotionUpdates()
```

## Discussion

To receive the latest device-motion data, examine the [`deviceMotion`](devicemotion.md) property.

## See Also

### Starting and Stopping Updates

- [`startDeviceMotionUpdates(to:withHandler:)`](startdevicemotionupdates(to_withhandler_)~644de1.md) — Starts device-motion updates with a handler.
- [`startConnectionStatusUpdates()`](startconnectionstatusupdates().md)
- [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md) — Stops device-motion updates.
- [`stopConnectionStatusUpdates()`](stopconnectionstatusupdates().md)
