---
title: "canSendWriteWithoutResponse"
path: /documentation/corebluetooth/cbperipheral/cansendwritewithoutresponse
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/cansendwritewithoutresponse
kind: property
module: Core Bluetooth
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# canSendWriteWithoutResponse

*Instance Property*

A Boolean value that indicates whether the remote device can send a write without a response.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var canSendWriteWithoutResponse: Bool { get }
```

## Discussion

If this value is [`false`](../../swift/false.md), flushing all current writes sets the value to [`true`](../../swift/true.md). This also results in a call to the delegate’s [`peripheralIsReady(toSendWriteWithoutResponse:)`](../cbperipheraldelegate/peripheralisready(tosendwritewithoutresponse_)~3bda39.md).

## See Also

### Monitoring a Peripheral’s Connection State

- [`state`](state.md) — The connection state of the peripheral.
- [`CBPeripheralState`](../cbperipheralstate.md) — Values representing the connection state of a peripheral.
