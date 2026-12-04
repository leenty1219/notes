---
title: "Central Manager Initialization Options"
path: /documentation/corebluetooth/central-manager-initialization-options
url: https://developer.apple.com/documentation/corebluetooth/central-manager-initialization-options
kind: collectionGroup
module: Core Bluetooth
---

# Central Manager Initialization Options

*API Collection*

Keys used to pass options when initializing a central manager.

## Topics

### Constants

- [`CBCentralManagerOptionShowPowerAlertKey`](cbcentralmanageroptionshowpoweralertkey.md) — A Boolean value that specifies whether the system warns the user if the app instantiates the central manager when Bluetooth service isn’t available.
- [`CBCentralManagerOptionRestoreIdentifierKey`](cbcentralmanageroptionrestoreidentifierkey.md) — A string containing a unique identifier (UID) for the central manager to instantiate.

## See Also

### Initializing a Central Manager

- [`init()`](cbcentralmanager/init().md) — Initializes the central manager without a delegate.
- [`init(delegate:queue:)`](cbcentralmanager/init(delegate_queue_)~7a8c2a.md) — Initializes the central manager with a specified delegate and dispatch queue.
- [`init(delegate:queue:options:)`](cbcentralmanager/init(delegate_queue_options_)~423c18.md) — Initializes the central manager with specified delegate, dispatch queue, and initialization options.
- [Central Manager State Restoration Options](central-manager-state-restoration-options.md) — Restore central manager state in scene-based apps.
