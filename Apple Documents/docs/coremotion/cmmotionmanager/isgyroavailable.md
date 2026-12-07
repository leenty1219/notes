---
title: "isGyroAvailable"
path: /documentation/coremotion/cmmotionmanager/isgyroavailable
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/isgyroavailable
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# isGyroAvailable

*Instance Property*

A Boolean value that indicates whether a gyroscope is available on the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var isGyroAvailable: Bool { get }
```

## Mentioned in

- [Getting raw gyroscope events](../getting-raw-gyroscope-events.md)

## See Also

### Related Documentation

- [`isGyroActive`](isgyroactive.md) — A Boolean value that determines whether gyroscope updates are currently happening.

### Determining the Availability of Services

- [`isDeviceMotionAvailable`](isdevicemotionavailable.md) — A Boolean value that indicates whether the device-motion service is available on the device.
- [`isAccelerometerAvailable`](isaccelerometeravailable.md) — A Boolean value that indicates whether an accelerometer is available on the device.
- [`isMagnetometerAvailable`](ismagnetometeravailable.md) — A Boolean value that indicates whether a magnetometer is available on the device.
