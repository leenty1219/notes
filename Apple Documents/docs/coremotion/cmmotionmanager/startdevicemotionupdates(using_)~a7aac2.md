---
title: "startDeviceMotionUpdates(using:)"
path: /documentation/coremotion/cmmotionmanager/startdevicemotionupdates(using:)
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/startdevicemotionupdates(using:)
kind: method
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# startDeviceMotionUpdates(using:)

*Instance Method*

Starts device-motion updates using a reference frame but without a block handler.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
func startDeviceMotionUpdates(using referenceFrame: CMAttitudeReferenceFrame)
```

## Parameters

- `referenceFrame`: A constant identifying the reference frame to use for device-motion updates. It’s your responsibility to specify a reference frame that’s available on the current device. Call [`availableAttitudeReferenceFrames()`](availableattitudereferenceframes().md) to determine which reference frames are currently available.

## Discussion

You can get the latest device-motion data through the [`deviceMotion`](devicemotion.md) property. You must call [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md) when you no longer want your app to process device-motion updates.

## See Also

### Managing device motion updates

- [`deviceMotionBody`](devicemotionbody.md) — A physical body or view that defines the coordinate system for device-motion data.
- [`showsDeviceMovementDisplay`](showsdevicemovementdisplay.md) — Controls whether the device-movement display is shown.
- [`deviceMotionUpdateInterval`](devicemotionupdateinterval.md) — The interval, in seconds, for providing device-motion updates to the block handler.
- [`startDeviceMotionUpdates(using:to:withHandler:)`](startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) — Starts device-motion updates on an operation queue and using a specified reference frame and block handler.
- [`startDeviceMotionUpdates(to:withHandler:)`](startdevicemotionupdates(to_withhandler_)~644de1.md) — Starts device-motion updates on an operation queue and using a specified block handler.
- [`startDeviceMotionUpdates()`](startdevicemotionupdates().md) — Starts device-motion updates without a block handler.
- [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md) — Stops device-motion updates.
- [`deviceMotion`](devicemotion.md) — The latest sample of device-motion data.
- [`CMDeviceMotionHandler`](../cmdevicemotionhandler.md) — The type of block callback for handling device-motion data.
