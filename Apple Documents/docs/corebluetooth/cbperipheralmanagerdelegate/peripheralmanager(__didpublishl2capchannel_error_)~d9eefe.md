---
title: "peripheralManager(_:didPublishL2CAPChannel:error:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didpublishl2capchannel:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didpublishl2capchannel:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralManager(_:didPublishL2CAPChannel:error:)

*Instance Method*

Tells the delegate that the peripheral manager created a listener for incoming L2CAP channel connections.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralManager(_ peripheral: CBPeripheralManager, didPublishL2CAPChannel PSM: CBL2CAPPSM, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral manager that published the channel.
- `PSM`: The Protocol/Service Multiplexer (PSM) of the published channel.
- `error`: The error that prevented publishing, or `nil` if no error occurred.

## Discussion

The peripheral manager calls this method after you call [`publishL2CAPChannel(withEncryption:)`](../cbperipheralmanager/publishl2capchannel(withencryption_)~1803bb.md). The `PSM` parameter contains the PSM assigned for the published channel.

## See Also

### Using L2CAP Channels

- [`peripheralManager(_:didUnpublishL2CAPChannel:error:)`](peripheralmanager(__didunpublishl2capchannel_error_)~b3b44d.md) — Tells the delegate that the peripheral manager removed a published service from the local system.
- [`peripheralManager(_:didOpen:error:)`](peripheralmanager(__didopen_error_)~8cd63e.md) — Tells the delegate that the peripheral manager opened an L2CAP channel.
