---
title: "characteristic"
path: /documentation/corebluetooth/cbattrequest/characteristic
url: https://developer.apple.com/documentation/corebluetooth/cbattrequest/characteristic
kind: property
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# characteristic

*Instance Property*

The characteristic to read or write the value of.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var characteristic: CBCharacteristic { get }
```

## See Also

### Requesting to Read and Write Characteristic Values

- [`central`](central.md) — The remote central device that originated the request.
- [`value`](value.md) — The data that the central reads from or writes to the peripheral.
- [`offset`](offset.md) — The zero-based index of the first byte for the read or write request.
