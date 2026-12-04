---
title: "CMDeviceMotionHandler"
path: /documentation/coremotion/cmdevicemotionhandler
url: https://developer.apple.com/documentation/coremotion/cmdevicemotionhandler
kind: typealias
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMDeviceMotionHandler

*Type Alias*

The type of block callback for handling device-motion data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
typealias CMDeviceMotionHandler = (CMDeviceMotion?, (any Error)?) -> Void
```

## Mentioned in

- [Getting processed device-motion data](getting-processed-device-motion-data.md)

## Discussion

Blocks of type `CMDeviceMotionHandler` are called when there is device-motion data to process. You pass the block into [`startDeviceMotionUpdates(to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(to_withhandler_)~644de1.md) as the second argument. Blocks of this type return no value but take two arguments:

- **`motion`**: A [`CMDeviceMotion`](cmdevicemotion.md) object, which encapsulates other objects and a structure representing attitude, rotation rate, gravity, and user acceleration.
- **`error`**: An error object representing an error encountered in providing device-motion data. If an error occurs, you should stop device-motion data updates and inform the user of the problem. If there is no error, this argument is `nil`. Core Motion errors are of the [`CMErrorDomain`](cmerrordomain.md) domain and the [`CMError`](cmerror.md) type.

## See Also

### Managing device motion updates

- [`deviceMotionBody`](cmmotionmanager/devicemotionbody.md) — A physical body or view that defines the coordinate system for device-motion data.
- [`showsDeviceMovementDisplay`](cmmotionmanager/showsdevicemovementdisplay.md) — Controls whether the device-movement display is shown.
- [`deviceMotionUpdateInterval`](cmmotionmanager/devicemotionupdateinterval.md) — The interval, in seconds, for providing device-motion updates to the block handler.
- [`startDeviceMotionUpdates(using:to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) — Starts device-motion updates on an operation queue and using a specified reference frame and block handler.
- [`startDeviceMotionUpdates(to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(to_withhandler_)~644de1.md) — Starts device-motion updates on an operation queue and using a specified block handler.
- [`startDeviceMotionUpdates(using:)`](cmmotionmanager/startdevicemotionupdates(using_)~a7aac2.md) — Starts device-motion updates using a reference frame but without a block handler.
- [`startDeviceMotionUpdates()`](cmmotionmanager/startdevicemotionupdates().md) — Starts device-motion updates without a block handler.
- [`stopDeviceMotionUpdates()`](cmmotionmanager/stopdevicemotionupdates().md) — Stops device-motion updates.
- [`deviceMotion`](cmmotionmanager/devicemotion.md) — The latest sample of device-motion data.
