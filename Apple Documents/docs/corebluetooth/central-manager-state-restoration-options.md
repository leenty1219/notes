---
title: "Central Manager State Restoration Options"
path: /documentation/corebluetooth/central-manager-state-restoration-options
url: https://developer.apple.com/documentation/corebluetooth/central-manager-state-restoration-options
kind: collectionGroup
module: Core Bluetooth
---

# Central Manager State Restoration Options

*API Collection*

Restore central manager state in scene-based apps.

## Overview

In scene-based apps that adopt [`UISceneDelegate`](../uikit/uiscenedelegate.md), the `launchOptions` dictionary is always `nil` on launch, and apps can no longer rely on the system to hand back central manager identifiers at launch.

Instead, generate a stable UID for each [`CBCentralManager`](cbcentralmanager.md), persist it (for example, in [`UserDefaults`](../foundation/userdefaults.md)) and pass it via [`CBCentralManagerOptionRestoreIdentifierKey`](cbcentralmanageroptionrestoreidentifierkey.md) when creating the manager on every launch. When restoration is available, Core Bluetooth calls [`centralManager(_:willRestoreState:)`](cbcentralmanagerdelegate/centralmanager(__willrestorestate_)~bce011.md) and passes the preserved state in the `dict` parameter.

```swift
func makeCentralManager(
    delegate: any CBCentralManagerDelegate
) -> CBCentralManager {
    let defaults = UserDefaults.standard
    let key = "MyCentralManagerUID"
    let uid: String
    if let saved = defaults.string(forKey: key) {
        uid = saved
    } else {
        uid = UUID().uuidString
        defaults.set(uid, forKey: key)
    }
    return CBCentralManager(
        delegate: delegate,
        queue: nil,
        options: [CBCentralManagerOptionRestoreIdentifierKey: uid]
    )
}
```

[`CBCentralManagerRestoredStatePeripheralsKey`](cbcentralmanagerrestoredstateperipheralskey.md) contains peripherals that were connected or had a pending connection when the app stopped. [`CBCentralManagerRestoredStateScanServicesKey`](cbcentralmanagerrestoredstatescanserviceskey.md) contains the service UUIDs your app was scanning for. [`CBCentralManagerRestoredStateScanOptionsKey`](cbcentralmanagerrestoredstatescanoptionskey.md) contains the scan options that were active. If your app also acts as a peripheral, see [Peripheral Manager State Restoration Options](peripheral-manager-state-restoration-options.md) for the equivalent pattern using [`CBPeripheralManagerOptionRestoreIdentifierKey`](cbperipheralmanageroptionrestoreidentifierkey.md).

## Topics

### State Restoration Options

- [`CBCentralManagerRestoredStatePeripheralsKey`](cbcentralmanagerrestoredstateperipheralskey.md) — An array of peripherals for use when restoring the state of a central manager.
- [`CBCentralManagerRestoredStateScanServicesKey`](cbcentralmanagerrestoredstatescanserviceskey.md) — An array of service IDs for use when restoring state.
- [`CBCentralManagerRestoredStateScanOptionsKey`](cbcentralmanagerrestoredstatescanoptionskey.md) — A dictionary of peripheral scan options for use when restoring state.

## See Also

### Initializing a Central Manager

- [`init()`](cbcentralmanager/init().md) — Initializes the central manager without a delegate.
- [`init(delegate:queue:)`](cbcentralmanager/init(delegate_queue_)~7a8c2a.md) — Initializes the central manager with a specified delegate and dispatch queue.
- [`init(delegate:queue:options:)`](cbcentralmanager/init(delegate_queue_options_)~423c18.md) — Initializes the central manager with specified delegate, dispatch queue, and initialization options.
- [Central Manager Initialization Options](central-manager-initialization-options.md) — Keys used to pass options when initializing a central manager.
