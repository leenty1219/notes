---
title: "unpublishL2CAPChannel(_:)"
path: /documentation/corebluetooth/cbperipheralmanager/unpublishl2capchannel(_:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/unpublishl2capchannel(_:)
kind: method
module: Core Bluetooth
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# unpublishL2CAPChannel(_:)

*Instance Method*

Removes a published service from the local system.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func unpublishL2CAPChannel(_ PSM: CBL2CAPPSM)
```

## Parameters

- `PSM`: The Protocol and Service Multiplexer (PSM) to remove from the system.

## Discussion

After you make this call, the peripheral manager accepts no new connections for this PSM, and closes any existing L2CAP channels using this PSM.

## See Also

### Using L2CAP Channels

- [`publishL2CAPChannel(withEncryption:)`](publishl2capchannel(withencryption_)~1803bb.md) — Creates a listener for incoming L2CAP channel connections.
