---
title: "CBCentralManager"
path: /documentation/corebluetooth/cbcentralmanager
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager
kind: class
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBCentralManager

*Class*

An object that scans for, discovers, connects to, and manages peripherals.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBCentralManager
```

## Overview

[`CBCentralManager`](cbcentralmanager.md) objects manage discovered or connected remote peripheral devices (represented by [`CBPeripheral`](cbperipheral.md) objects), including scanning for, discovering, and connecting to advertising peripherals.

Before calling the [`CBCentralManager`](cbcentralmanager.md) methods, set the state of the central manager object to powered on, as indicated by the [`CBCentralManagerState.poweredOn`](cbcentralmanagerstate/poweredon.md) constant. This state indicates that the central device (your iPhone or iPad, for instance) supports Bluetooth low energy and that Bluetooth is on and available for use.

## Topics

### Initializing a Central Manager

- [`init()`](cbcentralmanager/init().md) — Initializes the central manager without a delegate.
- [`init(delegate:queue:)`](cbcentralmanager/init(delegate_queue_)~7a8c2a.md) — Initializes the central manager with a specified delegate and dispatch queue.
- [`init(delegate:queue:options:)`](cbcentralmanager/init(delegate_queue_options_)~423c18.md) — Initializes the central manager with specified delegate, dispatch queue, and initialization options.
- [Central Manager Initialization Options](central-manager-initialization-options.md) — Keys used to pass options when initializing a central manager.
- [Central Manager State Restoration Options](central-manager-state-restoration-options.md) — Restore central manager state in scene-based apps.

### Establishing or Canceling Connections with Peripherals

- [`connect(_:options:)`](cbcentralmanager/connect(__options_)~4c6f21.md) — Establishes a local connection to a peripheral.
- [Peripheral Connection Options](peripheral-connection-options.md) — Keys used to pass options when connecting to a peripheral.
- [`cancelPeripheralConnection(_:)`](cbcentralmanager/cancelperipheralconnection(__)~54e8af.md) — Cancels an active or pending local connection to a peripheral.

### Retrieving Lists of Peripherals

- [`retrieveConnectedPeripherals(withServices:)`](cbcentralmanager/retrieveconnectedperipherals(withservices_)~1209ee.md) — Returns a list of the peripherals connected to the system whose services match a given set of criteria.
- [`retrievePeripherals(withIdentifiers:)`](cbcentralmanager/retrieveperipherals(withidentifiers_)~0e6c5f.md) — Returns a list of known peripherals by their identifiers.

### Scanning or Stopping Scans of Peripherals

- [`scanForPeripherals(withServices:options:)`](cbcentralmanager/scanforperipherals(withservices_options_)~5f798d.md) — Scans for peripherals that are advertising services.
- [Peripheral Scanning Options](peripheral-scanning-options.md) — Keys used to pass options when scanning for peripherals.
- [`stopScan()`](cbcentralmanager/stopscan().md) — Asks the central manager to stop scanning for peripherals.
- [`isScanning`](cbcentralmanager/isscanning.md) — A Boolean value that indicates whether the central is currently scanning.

### Inspecting Feature Support

- [`supports(_:)`](cbcentralmanager/supports(__)~fce470.md) — Returns a Boolean that indicates whether the device supports a specific set of features.
- [`CBCentralManager.Feature`](cbcentralmanager/feature.md) — An option set of device-specific features.

### Monitoring Properties

- [`delegate`](cbcentralmanager/delegate.md) — The delegate object that you want to receive central manager events.

### Receiving Connection Events

- [`registerForConnectionEvents(options:)`](cbcentralmanager/registerforconnectionevents(options_)~978246.md) — Register for an event notification when the central manager makes a connection matching the given options.
- [Peripheral Connection Options](peripheral-connection-options.md) — Keys used to pass options when connecting to a peripheral.
- [`CBConnectionEvent`](cbconnectionevent.md) — A change to the connection state of a peer.
- [`CBConnectionEventMatchingOption`](cbconnectioneventmatchingoption.md) — A set of options to use when registering for connection events.

### Deprecated

- [`CBCentralManagerState`](cbcentralmanagerstate.md) — Values that represent the current state of a central manager object. *(deprecated)*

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

### Centrals

- [`CBCentral`](cbcentral.md) — A remote device connected to a local app, which is acting as a peripheral.
- [`CBCentralManagerDelegate`](cbcentralmanagerdelegate.md) — A protocol that provides updates for the discovery and management of peripheral devices.
