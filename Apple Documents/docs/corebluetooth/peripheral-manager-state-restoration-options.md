---
title: "Peripheral Manager State Restoration Options"
path: /documentation/corebluetooth/peripheral-manager-state-restoration-options
url: https://developer.apple.com/documentation/corebluetooth/peripheral-manager-state-restoration-options
kind: collectionGroup
module: Core Bluetooth
---

# Peripheral Manager State Restoration Options

*API Collection*

Keys used to specify options when restoring the state of a peripheral manager.

## Topics

### State Restoration Dictionary Keys

- [`CBPeripheralManagerRestoredStateServicesKey`](cbperipheralmanagerrestoredstateserviceskey.md) — An array of restored peripheral services.
- [`CBPeripheralManagerRestoredStateAdvertisementDataKey`](cbperipheralmanagerrestoredstateadvertisementdatakey.md) — A dictionary of restored advertising data.

## See Also

### Monitoring Changes to the Peripheral Manager’s State

- [`peripheralManagerDidUpdateState(_:)`](cbperipheralmanagerdelegate/peripheralmanagerdidupdatestate(__)~1c7e81.md) — Tells the delegate the peripheral manager’s state updated.
- [`peripheralManager(_:willRestoreState:)`](cbperipheralmanagerdelegate/peripheralmanager(__willrestorestate_)~3da833.md) — Tells the delegate the system is about to restore the peripheral manager.
