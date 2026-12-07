---
title: "peripheralManager(_:didUnpublishL2CAPChannel:error:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didunpublishl2capchannel:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didunpublishl2capchannel:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralManager(_:didUnpublishL2CAPChannel:error:)

*Instance Method*

Tells the delegate that the peripheral manager removed a published service from the local system.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralManager(_ peripheral: CBPeripheralManager, didUnpublishL2CAPChannel PSM: CBL2CAPPSM, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral manager that stopped publishing.
- `PSM`: The Protocol/Service Multiplexer (PSM) of the channel that was unpublished.
- `error`: The error that occurred, or `nil` if no error occurred.

## Discussion

The peripheral manager calls this method after you call [`unpublishL2CAPChannel(_:)`](../cbperipheralmanager/unpublishl2capchannel(__)~4e5b99.md).

## See Also

### Using L2CAP Channels

- [`peripheralManager(_:didPublishL2CAPChannel:error:)`](peripheralmanager(__didpublishl2capchannel_error_)~d9eefe.md) — Tells the delegate that the peripheral manager created a listener for incoming L2CAP channel connections.
- [`peripheralManager(_:didOpen:error:)`](peripheralmanager(__didopen_error_)~8cd63e.md) — Tells the delegate that the peripheral manager opened an L2CAP channel.
