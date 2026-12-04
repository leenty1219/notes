---
title: "CBPeripheralState"
path: /documentation/corebluetooth/cbperipheralstate
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralstate
kind: enum
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBPeripheralState

*Enumeration*

Values representing the connection state of a peripheral.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CBPeripheralState
```

## Topics

### Peripheral States

- [`CBPeripheralState.disconnected`](cbperipheralstate/disconnected.md) — The peripheral isn’t connected to the central manager.
- [`CBPeripheralState.connecting`](cbperipheralstate/connecting.md) — The peripheral is in the process of connecting to the central manager.
- [`CBPeripheralState.connected`](cbperipheralstate/connected.md) — The peripheral is connected to the central manager.
- [`CBPeripheralState.disconnecting`](cbperipheralstate/disconnecting.md) — The peripheral is disconnecting from the central manager.

### Initializers

- [`init(rawValue:)`](cbperipheralstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring a Peripheral’s Connection State

- [`state`](cbperipheral/state.md) — The connection state of the peripheral.
- [`canSendWriteWithoutResponse`](cbperipheral/cansendwritewithoutresponse.md) — A Boolean value that indicates whether the remote device can send a write without a response.
