---
title: "openL2CAPChannel(_:)"
path: /documentation/corebluetooth/cbperipheral/openl2capchannel(_:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/openl2capchannel(_:)
kind: method
module: Core Bluetooth
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# openL2CAPChannel(_:)

*Instance Method*

Attempts to open an L2CAP channel to the peripheral using the supplied Protocol/Service Multiplexer (PSM).

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func openL2CAPChannel(_ PSM: CBL2CAPPSM)
```

## Parameters

- `PSM`: The PSM of the channel to open.

## See Also

### Working with L2CAP Channels

- [`CBL2CAPChannel`](../cbl2capchannel.md) — A live L2CAP connection to a remote device.
- [`CBL2CAPPSM`](../cbl2cappsm.md) — The type of PSM identifiers.
