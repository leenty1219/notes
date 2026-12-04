---
title: "publishL2CAPChannel(withEncryption:)"
path: /documentation/corebluetooth/cbperipheralmanager/publishl2capchannel(withencryption:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/publishl2capchannel(withencryption:)
kind: method
module: Core Bluetooth
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# publishL2CAPChannel(withEncryption:)

*Instance Method*

Creates a listener for incoming L2CAP channel connections.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func publishL2CAPChannel(withEncryption encryptionRequired: Bool)
```

## Parameters

- `encryptionRequired`: [`true`](../../swift/true.md) if the service requires link encryption before a stream can be established. [`false`](../../swift/false.md) if the service supports use over an unsecured link.

## Discussion

The system determines an unused Protocol and Service Multiplexer (PSM) at the time of publishing, and provides it to your app with [`peripheralManager(_:didPublishL2CAPChannel:error:)`](../cbperipheralmanagerdelegate/peripheralmanager(__didpublishl2capchannel_error_)~d9eefe.md). L2CAP channels aren’t discoverable by themselves, so it’s the app’s responsibility to handle PSM discovery on the client.

## See Also

### Using L2CAP Channels

- [`unpublishL2CAPChannel(_:)`](unpublishl2capchannel(__)~4e5b99.md) — Removes a published service from the local system.
