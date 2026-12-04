---
title: "isDeviceMotionAvailable"
path: /documentation/coremotion/cmmotionmanager/isdevicemotionavailable
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/isdevicemotionavailable
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# isDeviceMotionAvailable

*Instance Property*

A Boolean value that indicates whether the device-motion service is available on the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var isDeviceMotionAvailable: Bool { get }
```

## Mentioned in

- [Getting processed device-motion data](../getting-processed-device-motion-data.md)

## Discussion

The device-motion service is available if a device has both an accelerometer and a gyroscope. Because all devices have accelerometers, this property is functionally equivalent to [`isGyroAvailable`](isgyroavailable.md).

## See Also

### Related Documentation

- [`isDeviceMotionActive`](isdevicemotionactive.md) — A Boolean value that determines whether the app is receiving updates from the device-motion service.

### Determining the Availability of Services

- [`isAccelerometerAvailable`](isaccelerometeravailable.md) — A Boolean value that indicates whether an accelerometer is available on the device.
- [`isGyroAvailable`](isgyroavailable.md) — A Boolean value that indicates whether a gyroscope is available on the device.
- [`isMagnetometerAvailable`](ismagnetometeravailable.md) — A Boolean value that indicates whether a magnetometer is available on the device.
