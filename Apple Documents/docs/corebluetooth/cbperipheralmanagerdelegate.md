---
title: "CBPeripheralManagerDelegate"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate
kind: protocol
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBPeripheralManagerDelegate

*Protocol*

A protocol that provides updates for local peripheral state and interactions with remote central devices.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
protocol CBPeripheralManagerDelegate : NSObjectProtocol
```

## Overview

The delegate of a [`CBPeripheralManager`](cbperipheralmanager.md) object must adopt the [`CBPeripheralManagerDelegate`](cbperipheralmanagerdelegate.md) protocol, which consists of numerous optional methods and one required method. The delegate uses the protocol’s optional methods to verify publishing and advertising, and to monitor read, write, and subscription requests from remote central devices.

The protocol’s required one method, [`peripheralManagerDidUpdateState(_:)`](cbperipheralmanagerdelegate/peripheralmanagerdidupdatestate(__)~1c7e81.md), which Core Bluetooth calls whenever the peripheral manager’s state updates to indicate whether the peripheral manager is available.

## Topics

### Monitoring Changes to the Peripheral Manager’s State

- [`peripheralManagerDidUpdateState(_:)`](cbperipheralmanagerdelegate/peripheralmanagerdidupdatestate(__)~1c7e81.md) — Tells the delegate the peripheral manager’s state updated.
- [`peripheralManager(_:willRestoreState:)`](cbperipheralmanagerdelegate/peripheralmanager(__willrestorestate_)~3da833.md) — Tells the delegate the system is about to restore the peripheral manager.
- [Peripheral Manager State Restoration Options](peripheral-manager-state-restoration-options.md) — Keys used to specify options when restoring the state of a peripheral manager.

### Adding Services

- [`peripheralManager(_:didAdd:error:)`](cbperipheralmanagerdelegate/peripheralmanager(__didadd_error_)~e5ab85.md) — Tells the delegate the peripheral manager published a service to the local GATT database.

### Advertising Peripheral Data

- [`peripheralManagerDidStartAdvertising(_:error:)`](cbperipheralmanagerdelegate/peripheralmanagerdidstartadvertising(__error_)~35965f.md) — Tells the delegate the peripheral manager started advertising the local peripheral device’s data.

### Monitoring Subscriptions to Characteristic Values

- [`peripheralManager(_:central:didSubscribeTo:)`](cbperipheralmanagerdelegate/peripheralmanager(__central_didsubscribeto_)~395b85.md) — Tells the delegate that a remote central device subscribed to a characteristic’s value.
- [`peripheralManager(_:central:didUnsubscribeFrom:)`](cbperipheralmanagerdelegate/peripheralmanager(__central_didunsubscribefrom_)~789f71.md) — Tells the delegate that a remote central device unsubscribed from a characteristic’s value.
- [`peripheralManagerIsReady(toUpdateSubscribers:)`](cbperipheralmanagerdelegate/peripheralmanagerisready(toupdatesubscribers_)~25d02a.md) — Tells the delegate that a local peripheral device is ready to send characteristic value updates.

### Receiving Read and Write Requests

- [`peripheralManager(_:didReceiveRead:)`](cbperipheralmanagerdelegate/peripheralmanager(__didreceiveread_)~9249aa.md) — Tells the delegate that a local peripheral received an Attribute Protocol (ATT) read request for a characteristic with a dynamic value.
- [`peripheralManager(_:didReceiveWrite:)`](cbperipheralmanagerdelegate/peripheralmanager(__didreceivewrite_)~8fee7c.md) — Tells the delegate that a local peripheral device received an Attribute Protocol (ATT) write request for a characteristic with a dynamic value.

### Using L2CAP Channels

- [`peripheralManager(_:didPublishL2CAPChannel:error:)`](cbperipheralmanagerdelegate/peripheralmanager(__didpublishl2capchannel_error_)~d9eefe.md) — Tells the delegate that the peripheral manager created a listener for incoming L2CAP channel connections.
- [`peripheralManager(_:didUnpublishL2CAPChannel:error:)`](cbperipheralmanagerdelegate/peripheralmanager(__didunpublishl2capchannel_error_)~b3b44d.md) — Tells the delegate that the peripheral manager removed a published service from the local system.
- [`peripheralManager(_:didOpen:error:)`](cbperipheralmanagerdelegate/peripheralmanager(__didopen_error_)~8cd63e.md) — Tells the delegate that the peripheral manager opened an L2CAP channel.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Peripherals

- [`CBPeripheral`](cbperipheral.md) — A remote peripheral device.
- [`CBPeripheralDelegate`](cbperipheraldelegate.md) — A protocol that provides updates on the use of a peripheral’s services.
- [`CBPeripheralManager`](cbperipheralmanager.md) — An object that manages and advertises peripheral services exposed by this app.
- [`CBAttribute`](cbattribute.md) — A representation of common aspects of services offered by a peripheral.
- [`CBAttributePermissions`](cbattributepermissions.md) — Values that represent the read, write, and encryption permissions for a characteristic’s value.
