---
title: "CBPeripheralManagerConnectionLatency"
path: /documentation/corebluetooth/cbperipheralmanagerconnectionlatency
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerconnectionlatency
kind: enum
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBPeripheralManagerConnectionLatency

*Enumeration*

Values representing the connection latency of the peripheral manager.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CBPeripheralManagerConnectionLatency
```

## Topics

### Latency Values

- [`CBPeripheralManagerConnectionLatency.low`](cbperipheralmanagerconnectionlatency/low.md) — A latency setting indicating that prioritizes rapid communication over battery life.
- [`CBPeripheralManagerConnectionLatency.medium`](cbperipheralmanagerconnectionlatency/medium.md) — A latency setting that balances communication frequency and battery life.
- [`CBPeripheralManagerConnectionLatency.high`](cbperipheralmanagerconnectionlatency/high.md) — A latency setting that prioritizes extending battery life over rapid communication.

### Initializers

- [`init(rawValue:)`](cbperipheralmanagerconnectionlatency/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting Connection Latency

- [`setDesiredConnectionLatency(_:for:)`](cbperipheralmanager/setdesiredconnectionlatency(__for_)~c5ab69.md) — Sets the desired connection latency for an existing connection to a central device.
