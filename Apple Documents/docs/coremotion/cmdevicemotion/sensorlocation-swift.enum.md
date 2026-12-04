---
title: "CMDeviceMotion.SensorLocation"
path: /documentation/coremotion/cmdevicemotion/sensorlocation-swift.enum
url: https://developer.apple.com/documentation/coremotion/cmdevicemotion/sensorlocation-swift.enum
kind: enum
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMDeviceMotion.SensorLocation

*Enumeration*

Defines the device’s sensor locations.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
enum SensorLocation
```

## Topics

### Sensor Locations

- [`CMDeviceMotion.SensorLocation.default`](sensorlocation-swift.enum/default.md) — The default sensor location.
- [`CMDeviceMotion.SensorLocation.headphoneLeft`](sensorlocation-swift.enum/headphoneleft.md) — The sensor is in the left headphone.
- [`CMDeviceMotion.SensorLocation.headphoneRight`](sensorlocation-swift.enum/headphoneright.md) — The sensor is in the right headphone.

### Initializers

- [`init(rawValue:)`](sensorlocation-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the Sensor Location

- [`sensorLocation`](sensorlocation-swift.property.md) — The location of the sensors that compute the device-motion data.
