---
title: "stopDeviceMotionUpdates()"
path: /documentation/coremotion/cmmotionmanager/stopdevicemotionupdates()
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/stopdevicemotionupdates()
kind: method
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# stopDeviceMotionUpdates()

*Instance Method*

Stops device-motion updates.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
func stopDeviceMotionUpdates()
```

## Mentioned in

- [Getting processed device-motion data](../getting-processed-device-motion-data.md)

## See Also

### Managing device motion updates

- [`deviceMotionBody`](devicemotionbody.md) — A physical body or view that defines the coordinate system for device-motion data.
- [`showsDeviceMovementDisplay`](showsdevicemovementdisplay.md) — Controls whether the device-movement display is shown.
- [`deviceMotionUpdateInterval`](devicemotionupdateinterval.md) — The interval, in seconds, for providing device-motion updates to the block handler.
- [`startDeviceMotionUpdates(using:to:withHandler:)`](startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) — Starts device-motion updates on an operation queue and using a specified reference frame and block handler.
- [`startDeviceMotionUpdates(to:withHandler:)`](startdevicemotionupdates(to_withhandler_)~644de1.md) — Starts device-motion updates on an operation queue and using a specified block handler.
- [`startDeviceMotionUpdates(using:)`](startdevicemotionupdates(using_)~a7aac2.md) — Starts device-motion updates using a reference frame but without a block handler.
- [`startDeviceMotionUpdates()`](startdevicemotionupdates().md) — Starts device-motion updates without a block handler.
- [`deviceMotion`](devicemotion.md) — The latest sample of device-motion data.
- [`CMDeviceMotionHandler`](../cmdevicemotionhandler.md) — The type of block callback for handling device-motion data.
