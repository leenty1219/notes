---
title: "CBCentralManagerDelegate"
path: /documentation/corebluetooth/cbcentralmanagerdelegate
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerdelegate
kind: protocol
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBCentralManagerDelegate

*Protocol*

A protocol that provides updates for the discovery and management of peripheral devices.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
protocol CBCentralManagerDelegate : NSObjectProtocol
```

## Overview

The [`CBCentralManagerDelegate`](cbcentralmanagerdelegate.md) protocol defines the methods that a delegate of a [`CBCentralManager`](cbcentralmanager.md) object must adopt. The optional methods of the protocol allow the delegate to monitor the discovery, connectivity, and retrieval of peripheral devices. The only required method is [`centralManagerDidUpdateState(_:)`](cbcentralmanagerdelegate/centralmanagerdidupdatestate(__)~654b1b.md); the central manager calls this when its state updates, thereby indicating the availability of the central manager.

## Topics

### Monitoring Connections with Peripherals

- [`centralManager(_:didConnect:)`](cbcentralmanagerdelegate/centralmanager(__didconnect_)~79e12b.md) — Tells the delegate that the central manager connected to a peripheral.
- [`centralManager(_:didDisconnectPeripheral:error:)`](cbcentralmanagerdelegate/centralmanager(__diddisconnectperipheral_error_)~548737.md) — Tells the delegate that the central manager disconnected from a peripheral.
- [`centralManager(_:didFailToConnect:error:)`](cbcentralmanagerdelegate/centralmanager(__didfailtoconnect_error_)~481415.md) — Tells the delegate the central manager failed to create a connection with a peripheral.
- [`centralManager(_:connectionEventDidOccur:for:)`](cbcentralmanagerdelegate/centralmanager(__connectioneventdidoccur_for_)~762518.md) — Tells the delegate that a connection event occurred which matches the registered options.

### Discovering and Retrieving Peripherals

- [`centralManager(_:didDiscover:advertisementData:rssi:)`](cbcentralmanagerdelegate/centralmanager(__diddiscover_advertisementdata_rssi_)~80f7dc.md) — Tells the delegate the central manager discovered a peripheral while scanning for devices.
- [Advertisement Data Retrieval Keys](advertisement-data-retrieval-keys.md) — Keys used to specify items in a dictionary of peripheral advertisement data.

### Monitoring the Central Manager’s State

- [`centralManagerDidUpdateState(_:)`](cbcentralmanagerdelegate/centralmanagerdidupdatestate(__)~654b1b.md) — Tells the delegate the central manager’s state updated.
- [`centralManager(_:willRestoreState:)`](cbcentralmanagerdelegate/centralmanager(__willrestorestate_)~bce011.md) — Tells the delegate the system is about to restore the central manager.

### Monitoring the Central Manager’s Authorization

- [`centralManager(_:didUpdateANCSAuthorizationFor:)`](cbcentralmanagerdelegate/centralmanager(__didupdateancsauthorizationfor_)~a6096a.md) — Tells the delegate the authorization status changed for a ANCS-requiring connected peripheral.

### Instance Methods

- [`centralManager(_:didDisconnectPeripheral:timestamp:isReconnecting:error:)`](cbcentralmanagerdelegate/centralmanager(__diddisconnectperipheral_timestamp_isreconnecting_error_)~2a55a2.md)

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Centrals

- [`CBCentral`](cbcentral.md) — A remote device connected to a local app, which is acting as a peripheral.
- [`CBCentralManager`](cbcentralmanager.md) — An object that scans for, discovers, connects to, and manages peripherals.
