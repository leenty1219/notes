---
title: "CBConnectPeripheralOptionStartDelayKey"
path: /documentation/corebluetooth/cbconnectperipheraloptionstartdelaykey
url: https://developer.apple.com/documentation/corebluetooth/cbconnectperipheraloptionstartdelaykey
kind: var
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBConnectPeripheralOptionStartDelayKey

*Global Variable*

An option that indicates a delay before the system makes a connection.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let CBConnectPeripheralOptionStartDelayKey: String
```

## Discussion

The corresponding value is an [`NSNumber`](../foundation/nsnumber.md) that indicates the duration of the delay in seconds.

## See Also

### Options

- [`CBConnectPeripheralOptionEnableAutoReconnect`](cbconnectperipheraloptionenableautoreconnect.md) — A Boolean value that specifies whether the system automatically reconnects with a peripheral.
- [`CBConnectPeripheralOptionEnableTransportBridgingKey`](cbconnectperipheraloptionenabletransportbridgingkey.md) — An option to bridge classic Bluetooth technology profiles, if already connected over Bluetooth Low Energy.
- [`CBConnectPeripheralOptionNotifyOnConnectionKey`](cbconnectperipheraloptionnotifyonconnectionkey.md) — A Boolean value that specifies whether the system should display an alert when connecting a peripheral in the background.
- [`CBConnectPeripheralOptionNotifyOnDisconnectionKey`](cbconnectperipheraloptionnotifyondisconnectionkey.md) — A Boolean value that specifies whether the system should display an alert when disconnecting a peripheral in the background.
- [`CBConnectPeripheralOptionNotifyOnNotificationKey`](cbconnectperipheraloptionnotifyonnotificationkey.md) — A Boolean value that specifies whether the system should display an alert for any notification sent by a peripheral.
- [`CBConnectPeripheralOptionRequiresANCS`](cbconnectperipheraloptionrequiresancs.md) — An option to require Apple Notification Center Service (ANCS) when connecting a device.
