---
title: "CBPeripheralDelegate"
path: /documentation/corebluetooth/cbperipheraldelegate
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate
kind: protocol
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBPeripheralDelegate

*Protocol*

A protocol that provides updates on the use of a peripheral’s services.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
protocol CBPeripheralDelegate : NSObjectProtocol
```

## Overview

The delegate of a [`CBPeripheral`](cbperipheral.md) object must adopt the [`CBPeripheralDelegate`](cbperipheraldelegate.md) protocol. The delegate uses this protocol’s methods to monitor the discovery, exploration, and interaction of a remote peripheral’s services and properties. This protocol doesn’t have any required methods.

## Topics

### Discovering Services

- [`peripheral(_:didDiscoverServices:)`](cbperipheraldelegate/peripheral(__diddiscoverservices_)~d02827.md) — Tells the delegate that peripheral service discovery succeeded.
- [`peripheral(_:didDiscoverIncludedServicesFor:error:)`](cbperipheraldelegate/peripheral(__diddiscoverincludedservicesfor_error_)~df0cd7.md) — Tells the delegate that discovering included services within the indicated service completed.

### Discovering Characteristics and their Descriptors

- [`peripheral(_:didDiscoverCharacteristicsFor:error:)`](cbperipheraldelegate/peripheral(__diddiscovercharacteristicsfor_error_)~b93238.md) — Tells the delegate that the peripheral found characteristics for a service.
- [`peripheral(_:didDiscoverDescriptorsFor:error:)`](cbperipheraldelegate/peripheral(__diddiscoverdescriptorsfor_error_)~2ff3f0.md) — Tells the delegate that the peripheral found descriptors for a characteristic.

### Retrieving Characteristic and Descriptor Values

- [`peripheral(_:didUpdateValueFor:error:)`](cbperipheraldelegate/peripheral(__didupdatevaluefor_error_)-1xyna~dd1403.md) — Tells the delegate that retrieving the specified characteristic’s value succeeded, or that the characteristic’s value changed.
- [`peripheral(_:didUpdateValueFor:error:)`](cbperipheraldelegate/peripheral(__didupdatevaluefor_error_)-1t3wm~1343ac.md) — Tells the delegate that retrieving a specified characteristic descriptor’s value succeeded.

### Writing Characteristic and Descriptor Values

- [`peripheral(_:didWriteValueFor:error:)`](cbperipheraldelegate/peripheral(__didwritevaluefor_error_)-4f5ea~b6cb79.md) — Tells the delegate that the peripheral successfully set a value for the characteristic.
- [`peripheral(_:didWriteValueFor:error:)`](cbperipheraldelegate/peripheral(__didwritevaluefor_error_)-1ybl3~90d865.md) — Tells the delegate that the peripheral successfully set a value for the descriptor.
- [`peripheralIsReady(toSendWriteWithoutResponse:)`](cbperipheraldelegate/peripheralisready(tosendwritewithoutresponse_)~3bda39.md) — Tells the delegate that a peripheral is again ready to send characteristic updates.

### Managing Notifications for a Characteristic’s Value

- [`peripheral(_:didUpdateNotificationStateFor:error:)`](cbperipheraldelegate/peripheral(__didupdatenotificationstatefor_error_)~90826c.md) — Tells the delegate that the peripheral received a request to start or stop providing notifications for a specified characteristic’s value.

### Retrieving a Peripheral’s RSSI Data

- [`peripheral(_:didReadRSSI:error:)`](cbperipheraldelegate/peripheral(__didreadrssi_error_)~5f8590.md) — Tells the delegate that retrieving the value of the peripheral’s current Received Signal Strength Indicator (RSSI) succeeded.
- [`peripheralDidUpdateRSSI(_:error:)`](cbperipheraldelegate/peripheraldidupdaterssi(__error_)~828d32.md) — Tells the delegate that retrieving the value of the peripheral’s current Received Signal Strength Indicator (RSSI) succeeded. *(deprecated)*

### Monitoring Changes to a Peripheral’s Name or Services

- [`peripheralDidUpdateName(_:)`](cbperipheraldelegate/peripheraldidupdatename(__)~65e795.md) — Tells the delegate that a peripheral’s name changed.
- [`peripheral(_:didModifyServices:)`](cbperipheraldelegate/peripheral(__didmodifyservices_)~c78312.md) — Tells the delegate that a peripheral’s services changed.

### Monitoring L2CAP Channels

- [`peripheral(_:didOpen:error:)`](cbperipheraldelegate/peripheral(__didopen_error_)~0f88ba.md) — Delivers the result of an attempt to open an L2CAP channel.

### Instance Methods

- [`peripheral(_:didCompleteChannelSoundingSession:)`](cbperipheraldelegate/peripheral(__didcompletechannelsoundingsession_)~12ba3b.md)
- [`peripheral(_:didReceive:error:)`](cbperipheraldelegate/peripheral(__didreceive_error_)~7b02b5.md)

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Peripherals

- [`CBPeripheral`](cbperipheral.md) — A remote peripheral device.
- [`CBPeripheralManager`](cbperipheralmanager.md) — An object that manages and advertises peripheral services exposed by this app.
- [`CBPeripheralManagerDelegate`](cbperipheralmanagerdelegate.md) — A protocol that provides updates for local peripheral state and interactions with remote central devices.
- [`CBAttribute`](cbattribute.md) — A representation of common aspects of services offered by a peripheral.
- [`CBAttributePermissions`](cbattributepermissions.md) — Values that represent the read, write, and encryption permissions for a characteristic’s value.
