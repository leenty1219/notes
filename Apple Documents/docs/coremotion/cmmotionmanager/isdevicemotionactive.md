---
title: "isDeviceMotionActive"
path: /documentation/coremotion/cmmotionmanager/isdevicemotionactive
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/isdevicemotionactive
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# isDeviceMotionActive

*Instance Property*

A Boolean value that determines whether the app is receiving updates from the device-motion service.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var isDeviceMotionActive: Bool { get }
```

## Discussion

This property indicates whether [`startDeviceMotionUpdates(to:withHandler:)`](startdevicemotionupdates(to_withhandler_)~644de1.md) or [`startDeviceMotionUpdates()`](startdevicemotionupdates().md) has been called since the last time [`stopDeviceMotionUpdates()`](stopdevicemotionupdates().md) was called.

## See Also

### Related Documentation

- [`isDeviceMotionAvailable`](isdevicemotionavailable.md) — A Boolean value that indicates whether the device-motion service is available on the device.

### Determining Which Services Are Active

- [`isAccelerometerActive`](isaccelerometeractive.md) — A Boolean value that indicates whether accelerometer updates are currently happening.
- [`isGyroActive`](isgyroactive.md) — A Boolean value that determines whether gyroscope updates are currently happening.
- [`isMagnetometerActive`](ismagnetometeractive.md) — A Boolean value that determines whether magnetometer updates are currently happening.
