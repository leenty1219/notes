---
title: "isGyroActive"
path: /documentation/coremotion/cmmotionmanager/isgyroactive
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/isgyroactive
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# isGyroActive

*Instance Property*

A Boolean value that determines whether gyroscope updates are currently happening.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var isGyroActive: Bool { get }
```

## Discussion

This property indicates whether [`startGyroUpdates(to:withHandler:)`](startgyroupdates(to_withhandler_)~2fdd55.md) or [`startGyroUpdates()`](startgyroupdates().md) has been called since the last time [`stopGyroUpdates()`](stopgyroupdates().md) was called. (If the start methods hadn’t been called, the app could be getting updates from the gyroscope after calling, for example, [`startDeviceMotionUpdates()`](startdevicemotionupdates().md), but this property would return [`false`](../../swift/false.md).)

## See Also

### Related Documentation

- [`isGyroAvailable`](isgyroavailable.md) — A Boolean value that indicates whether a gyroscope is available on the device.

### Determining Which Services Are Active

- [`isDeviceMotionActive`](isdevicemotionactive.md) — A Boolean value that determines whether the app is receiving updates from the device-motion service.
- [`isAccelerometerActive`](isaccelerometeractive.md) — A Boolean value that indicates whether accelerometer updates are currently happening.
- [`isMagnetometerActive`](ismagnetometeractive.md) — A Boolean value that determines whether magnetometer updates are currently happening.
