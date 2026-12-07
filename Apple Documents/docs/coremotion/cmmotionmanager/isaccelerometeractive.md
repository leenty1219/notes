---
title: "isAccelerometerActive"
path: /documentation/coremotion/cmmotionmanager/isaccelerometeractive
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/isaccelerometeractive
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# isAccelerometerActive

*Instance Property*

A Boolean value that indicates whether accelerometer updates are currently happening.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var isAccelerometerActive: Bool { get }
```

## Discussion

This property indicates whether [`startAccelerometerUpdates(to:withHandler:)`](startaccelerometerupdates(to_withhandler_)~db1c0f.md) or [`startAccelerometerUpdates()`](startaccelerometerupdates().md) has been called since the last time [`stopAccelerometerUpdates()`](stopaccelerometerupdates().md) was called. (If the start methods hadn’t been called, the app could be getting updates from the accelerometer after calling, for example, [`startDeviceMotionUpdates()`](startdevicemotionupdates().md), but this property would return [`false`](../../swift/false.md).)

## See Also

### Related Documentation

- [`isAccelerometerAvailable`](isaccelerometeravailable.md) — A Boolean value that indicates whether an accelerometer is available on the device.

### Determining Which Services Are Active

- [`isDeviceMotionActive`](isdevicemotionactive.md) — A Boolean value that determines whether the app is receiving updates from the device-motion service.
- [`isGyroActive`](isgyroactive.md) — A Boolean value that determines whether gyroscope updates are currently happening.
- [`isMagnetometerActive`](ismagnetometeractive.md) — A Boolean value that determines whether magnetometer updates are currently happening.
