---
title: "CMOdometerOriginDevice"
path: /documentation/coremotion/cmodometerorigindevice
url: https://developer.apple.com/documentation/coremotion/cmodometerorigindevice
kind: enum
module: Core Motion
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 10.15+, visionOS 1.0+, watchOS 8.4+"
---

# CMOdometerOriginDevice

*Enumeration*

The device that the odometer sample originates from.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 10.15+, visionOS 1.0+, watchOS 8.4+

```swift
enum CMOdometerOriginDevice
```

## Topics

### Device origins

- [`CMOdometerOriginDevice.unknown`](cmodometerorigindevice/unknown.md) — The origin of the odometer sample is unknown.
- [`CMOdometerOriginDevice.local`](cmodometerorigindevice/local.md) — The origin of the odometer sample comes from the same device that requests the sample.
- [`CMOdometerOriginDevice.remote`](cmodometerorigindevice/remote.md) — The origin of the odometer sample comes from a device that’s paired with the local device.

### Initializers

- [`init(rawValue:)`](cmodometerorigindevice/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the device

- [`originDevice`](cmodometerdata/origindevice.md) — The device that measures the data.
