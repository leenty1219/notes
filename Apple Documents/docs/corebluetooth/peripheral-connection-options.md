---
title: "Peripheral Connection Options"
path: /documentation/corebluetooth/peripheral-connection-options
url: https://developer.apple.com/documentation/corebluetooth/peripheral-connection-options
kind: collectionGroup
module: Core Bluetooth
---

# Peripheral Connection Options

*API Collection*

Keys used to pass options when connecting to a peripheral.

## Topics

### Options

- [`CBConnectPeripheralOptionEnableAutoReconnect`](cbconnectperipheraloptionenableautoreconnect.md) — A Boolean value that specifies whether the system automatically reconnects with a peripheral.
- [`CBConnectPeripheralOptionEnableTransportBridgingKey`](cbconnectperipheraloptionenabletransportbridgingkey.md) — An option to bridge classic Bluetooth technology profiles, if already connected over Bluetooth Low Energy.
- [`CBConnectPeripheralOptionNotifyOnConnectionKey`](cbconnectperipheraloptionnotifyonconnectionkey.md) — A Boolean value that specifies whether the system should display an alert when connecting a peripheral in the background.
- [`CBConnectPeripheralOptionNotifyOnDisconnectionKey`](cbconnectperipheraloptionnotifyondisconnectionkey.md) — A Boolean value that specifies whether the system should display an alert when disconnecting a peripheral in the background.
- [`CBConnectPeripheralOptionNotifyOnNotificationKey`](cbconnectperipheraloptionnotifyonnotificationkey.md) — A Boolean value that specifies whether the system should display an alert for any notification sent by a peripheral.
- [`CBConnectPeripheralOptionRequiresANCS`](cbconnectperipheraloptionrequiresancs.md) — An option to require Apple Notification Center Service (ANCS) when connecting a device.
- [`CBConnectPeripheralOptionStartDelayKey`](cbconnectperipheraloptionstartdelaykey.md) — An option that indicates a delay before the system makes a connection.

## See Also

### Establishing or Canceling Connections with Peripherals

- [`connect(_:options:)`](cbcentralmanager/connect(__options_)~4c6f21.md) — Establishes a local connection to a peripheral.
- [`cancelPeripheralConnection(_:)`](cbcentralmanager/cancelperipheralconnection(__)~54e8af.md) — Cancels an active or pending local connection to a peripheral.
