---
title: "Peripheral Manager Initialization Options"
path: /documentation/corebluetooth/peripheral-manager-initialization-options
url: https://developer.apple.com/documentation/corebluetooth/peripheral-manager-initialization-options
kind: collectionGroup
module: Core Bluetooth
---

# Peripheral Manager Initialization Options

*API Collection*

Keys used to specify options when creating a peripheral manager.

## Topics

### Initialization Options

- [`CBPeripheralManagerOptionShowPowerAlertKey`](cbperipheralmanageroptionshowpoweralertkey.md) — A Boolean value specifying whether the system should warn if Bluetooth is in the powered-off state when instantiating the peripheral manager.
- [`CBPeripheralManagerOptionRestoreIdentifierKey`](cbperipheralmanageroptionrestoreidentifierkey.md) — A string containing a unique identifier (UID) for the peripheral manager to instantiate.

## See Also

### Initializing a Peripheral Manager

- [`init()`](cbperipheralmanager/init().md) — Initializes the peripheral manager without a delegate.
- [`init(delegate:queue:)`](cbperipheralmanager/init(delegate_queue_)~7a8c2a.md) — Initializes the peripheral manager with a specified delegate and dispatch queue.
- [`init(delegate:queue:options:)`](cbperipheralmanager/init(delegate_queue_options_)~423c18.md) — Initializes the peripheral manager with a specified delegate, dispatch queue, and initialization options.
- [`delegate`](cbperipheralmanager/delegate.md) — The delegate object specified to receive peripheral events.
