---
title: "isMagnetometerActive"
path: /documentation/coremotion/cmmotionmanager/ismagnetometeractive
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/ismagnetometeractive
kind: property
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# isMagnetometerActive

*Instance Property*

A Boolean value that determines whether magnetometer updates are currently happening.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
var isMagnetometerActive: Bool { get }
```

## Discussion

This property indicates whether the [`startMagnetometerUpdates(to:withHandler:)`](startmagnetometerupdates(to_withhandler_)~7b423c.md) or [`startMagnetometerUpdates()`](startmagnetometerupdates().md) method has been called since the last time the [`stopMagnetometerUpdates()`](stopmagnetometerupdates().md) method was called. (If the start methods hadn’t been called, the app could be getting updates from the magnetometer after calling, for example, [`startDeviceMotionUpdates()`](startdevicemotionupdates().md), but this property would return [`false`](../../swift/false.md).)

## See Also

### Related Documentation

- [`isMagnetometerAvailable`](ismagnetometeravailable.md) — A Boolean value that indicates whether a magnetometer is available on the device.

### Determining Which Services Are Active

- [`isDeviceMotionActive`](isdevicemotionactive.md) — A Boolean value that determines whether the app is receiving updates from the device-motion service.
- [`isAccelerometerActive`](isaccelerometeractive.md) — A Boolean value that indicates whether accelerometer updates are currently happening.
- [`isGyroActive`](isgyroactive.md) — A Boolean value that determines whether gyroscope updates are currently happening.
