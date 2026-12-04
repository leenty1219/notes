---
title: "peripheralManager(_:didOpen:error:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didopen:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didopen:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# peripheralManager(_:didOpen:error:)

*Instance Method*

Tells the delegate that the peripheral manager opened an L2CAP channel.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
optional func peripheralManager(_ peripheral: CBPeripheralManager, didOpen channel: CBL2CAPChannel?, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral manager that opened the channel.
- `channel`: The channel opened by the manager.
- `error`: The error that occurred, or `nil` if no error occurred.

## Discussion

The peripheral manager calls this method after you call [`publishL2CAPChannel(withEncryption:)`](../cbperipheralmanager/publishl2capchannel(withencryption_)~1803bb.md).

## See Also

### Using L2CAP Channels

- [`peripheralManager(_:didPublishL2CAPChannel:error:)`](peripheralmanager(__didpublishl2capchannel_error_)~d9eefe.md) — Tells the delegate that the peripheral manager created a listener for incoming L2CAP channel connections.
- [`peripheralManager(_:didUnpublishL2CAPChannel:error:)`](peripheralmanager(__didunpublishl2capchannel_error_)~b3b44d.md) — Tells the delegate that the peripheral manager removed a published service from the local system.
