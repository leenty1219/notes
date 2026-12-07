---
title: "showsDeviceMovementDisplay"
path: /documentation/coremotion/cmmotionmanager/showsdevicemovementdisplay
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/showsdevicemovementdisplay
kind: property
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# showsDeviceMovementDisplay

*Instance Property*

Controls whether the device-movement display is shown.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var showsDeviceMovementDisplay: Bool { get set }
```

## Discussion

When a device requires movement (for example, to calibrate the compass), the value of this property indicates if the system’s device-movement display should be shown. When a device requires movement, the block handler of type [`CMDeviceMotionHandler`](../cmdevicemotionhandler.md) reports the [`CMErrorDeviceRequiresMovement`](../cmerrordevicerequiresmovement.md) error once. By default, this property is [`false`](../../swift/false.md).

## See Also

### Managing device motion updates

- [`deviceMotionBody`](devicemotionbody.md) — A physical body or view that defines the coordinate system for device-motion data.
- [`deviceMotionUpdateInterval`](devicemotionupdateinterval.md) — The interval, in seconds, for providing device-motion updates to the block handler.
- [`startDeviceMotionUpdates(using:to:withHandler:)`](startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) — Starts device-motion updates on an operation queue and using a specified reference frame and block handler.
- [`startDeviceMotionUpdates(to:withHandler:)`](startdevicemotionupdates(to_withhandler_)~644de1.md) — Starts device-motion updates on an operation queue and using a specified block handler.
- [`startDeviceMotionUpdates(using:)`](startdevicemotionupdates(using_)~a7aac2.md) — Starts device-motion updates using a reference frame but without a block handler.
- [`startDeviceMotionUpdates()`](startdevicemotionupdates().md) — Starts device-motion updates without a block handler.
- [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md) — Stops device-motion updates.
- [`deviceMotion`](devicemotion.md) — The latest sample of device-motion data.
- [`CMDeviceMotionHandler`](../cmdevicemotionhandler.md) — The type of block callback for handling device-motion data.
