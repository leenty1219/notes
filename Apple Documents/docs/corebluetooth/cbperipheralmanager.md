---
title: "CBPeripheralManager"
path: /documentation/corebluetooth/cbperipheralmanager
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager
kind: class
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBPeripheralManager

*Class*

An object that manages and advertises peripheral services exposed by this app.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBPeripheralManager
```

## Overview

Core Bluetooth uses [`CBPeripheralManager`](cbperipheralmanager.md) objects to manage published services within the local peripheral’s Generic Attribute Profile (GATT) database and to advertise these services to central devices (represented by [`CBCentral`](cbcentral.md) objects). While a service is in the database, any connected central can see and connect to it. That said, if your app hasn’t specified the `bluetooth-peripheral` background mode, the contents of its services become disabled when it’s in the background or in a suspended state. In this scenario, any remote central trying to access the service’s characteristic value or characteristic descriptors receives an error.

Before you call [`CBPeripheralManager`](cbperipheralmanager.md) methods, the peripheral manager object must be in the powered-on state, as indicated by the [`CBPeripheralManagerState.poweredOn`](cbperipheralmanagerstate/poweredon.md). This state indicates that the device (your iPhone or iPad, for instance) supports Bluetooth low energy and that its Bluetooth is on and available for use.

In watchOS, tvOS, and visionOS, you can’t advertise services using a [`CBPeripheralManager`](cbperipheralmanager.md) object because support for doing so is unavailable.

## Topics

### Initializing a Peripheral Manager

- [`init()`](cbperipheralmanager/init().md) — Initializes the peripheral manager without a delegate.
- [`init(delegate:queue:)`](cbperipheralmanager/init(delegate_queue_)~7a8c2a.md) — Initializes the peripheral manager with a specified delegate and dispatch queue.
- [`init(delegate:queue:options:)`](cbperipheralmanager/init(delegate_queue_options_)~423c18.md) — Initializes the peripheral manager with a specified delegate, dispatch queue, and initialization options.
- [`delegate`](cbperipheralmanager/delegate.md) — The delegate object specified to receive peripheral events.
- [Peripheral Manager Initialization Options](peripheral-manager-initialization-options.md) — Keys used to specify options when creating a peripheral manager.

### Monitoring the State of a Peripheral Manager

- [`authorizationStatus()`](cbperipheralmanager/authorizationstatus().md) — Returns the app’s authorization status for sharing data while in the background. *(deprecated)*
- [`CBPeripheralManagerAuthorizationStatus`](cbperipheralmanagerauthorizationstatus.md) — Values representing the current authorization state of the peripheral manager. *(deprecated)*
- [`CBPeripheralManagerState`](cbperipheralmanagerstate.md) — Values that represent the current state of the peripheral manager. *(deprecated)*

### Adding and Removing Services

- [`add(_:)`](cbperipheralmanager/add(__)~29d7c7.md) — Publishes a service and any of its associated characteristics and characteristic descriptors to the local GATT database.
- [`remove(_:)`](cbperipheralmanager/remove(__)~429b14.md) — Removes a specified published service from the local GATT database.
- [`removeAllServices()`](cbperipheralmanager/removeallservices().md) — Removes all published services from the local GATT database.

### Managing Advertising

- [`startAdvertising(_:)`](cbperipheralmanager/startadvertising(__)~93a4f9.md) — Advertises peripheral manager data.
- [Advertising Data](advertising-data.md)
- [`stopAdvertising()`](cbperipheralmanager/stopadvertising().md) — Stops advertising peripheral manager data.
- [`isAdvertising`](cbperipheralmanager/isadvertising.md) — A Boolean value that indicates whether the peripheral is advertising data.

### Sending Updates of a Characteristic’s Value

- [`updateValue(_:for:onSubscribedCentrals:)`](cbperipheralmanager/updatevalue(__for_onsubscribedcentrals_)~789d68.md) — Send an updated characteristic value to one or more subscribed centrals, using a notification or indication.

### Responding to Read and Write Requests

- [`respond(to:withResult:)`](cbperipheralmanager/respond(to_withresult_)~58e103.md) — Responds to a read or write request from a connected central.

### Setting Connection Latency

- [`setDesiredConnectionLatency(_:for:)`](cbperipheralmanager/setdesiredconnectionlatency(__for_)~c5ab69.md) — Sets the desired connection latency for an existing connection to a central device.
- [`CBPeripheralManagerConnectionLatency`](cbperipheralmanagerconnectionlatency.md) — Values representing the connection latency of the peripheral manager.

### Using L2CAP Channels

- [`publishL2CAPChannel(withEncryption:)`](cbperipheralmanager/publishl2capchannel(withencryption_)~1803bb.md) — Creates a listener for incoming L2CAP channel connections.
- [`unpublishL2CAPChannel(_:)`](cbperipheralmanager/unpublishl2capchannel(__)~4e5b99.md) — Removes a published service from the local system.

## Relationships

### Inherits From

- [`CBManager`](cbmanager.md) — The abstract base class that manages central and peripheral objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Peripherals

- [`CBPeripheral`](cbperipheral.md) — A remote peripheral device.
- [`CBPeripheralDelegate`](cbperipheraldelegate.md) — A protocol that provides updates on the use of a peripheral’s services.
- [`CBPeripheralManagerDelegate`](cbperipheralmanagerdelegate.md) — A protocol that provides updates for local peripheral state and interactions with remote central devices.
- [`CBAttribute`](cbattribute.md) — A representation of common aspects of services offered by a peripheral.
- [`CBAttributePermissions`](cbattributepermissions.md) — Values that represent the read, write, and encryption permissions for a characteristic’s value.
