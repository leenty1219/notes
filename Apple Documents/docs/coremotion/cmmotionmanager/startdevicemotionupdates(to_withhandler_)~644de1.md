---
title: "startDeviceMotionUpdates(to:withHandler:)"
path: /documentation/coremotion/cmmotionmanager/startdevicemotionupdates(to:withhandler:)
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/startdevicemotionupdates(to:withhandler:)
kind: method
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# startDeviceMotionUpdates(to:withHandler:)

*Instance Method*

Starts device-motion updates on an operation queue and using a specified block handler.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
func startDeviceMotionUpdates(to queue: OperationQueue, withHandler handler: @escaping CMDeviceMotionHandler)
```

## Parameters

- `queue`: An operation queue provided by the caller. Because the processed events might arrive at a high rate, using the main operation queue is not recommended.
- `handler`: A block that is invoked with each update to handle new device-motion data. The block must conform to the [`CMDeviceMotionHandler`](../cmdevicemotionhandler.md) type.

## Discussion

This method reports motion relative to the reference frame in the [`attitudeReferenceFrame`](attitudereferenceframe.md) property. You must call [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md) when you no longer want your app to process device-motion updates.

## See Also

### Managing device motion updates

- [`deviceMotionBody`](devicemotionbody.md) — A physical body or view that defines the coordinate system for device-motion data.
- [`showsDeviceMovementDisplay`](showsdevicemovementdisplay.md) — Controls whether the device-movement display is shown.
- [`deviceMotionUpdateInterval`](devicemotionupdateinterval.md) — The interval, in seconds, for providing device-motion updates to the block handler.
- [`startDeviceMotionUpdates(using:to:withHandler:)`](startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) — Starts device-motion updates on an operation queue and using a specified reference frame and block handler.
- [`startDeviceMotionUpdates(using:)`](startdevicemotionupdates(using_)~a7aac2.md) — Starts device-motion updates using a reference frame but without a block handler.
- [`startDeviceMotionUpdates()`](startdevicemotionupdates().md) — Starts device-motion updates without a block handler.
- [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md) — Stops device-motion updates.
- [`deviceMotion`](devicemotion.md) — The latest sample of device-motion data.
- [`CMDeviceMotionHandler`](../cmdevicemotionhandler.md) — The type of block callback for handling device-motion data.
