---
title: "startDeviceMotionUpdates(to:withHandler:)"
path: /documentation/coremotion/cmheadphonemotionmanager/startdevicemotionupdates(to:withhandler:)
url: https://developer.apple.com/documentation/coremotion/cmheadphonemotionmanager/startdevicemotionupdates(to:withhandler:)
kind: method
module: Core Motion
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+"
---

# startDeviceMotionUpdates(to:withHandler:)

*Instance Method*

Starts device-motion updates with a handler.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+

```swift
func startDeviceMotionUpdates(to queue: OperationQueue, withHandler handler: @escaping CMHeadphoneMotionManager.DeviceMotionHandler)
```

## Parameters

- `queue`: The queue for handling updates.
- `handler`: The handler that receives the updates.

## See Also

### Starting and Stopping Updates

- [`startDeviceMotionUpdates()`](startdevicemotionupdates().md) — Starts device-motion updates.
- [`startConnectionStatusUpdates()`](startconnectionstatusupdates().md)
- [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md) — Stops device-motion updates.
- [`stopConnectionStatusUpdates()`](stopconnectionstatusupdates().md)
