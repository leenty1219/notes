---
title: "centralManagerDidUpdateState(_:)"
path: /documentation/corebluetooth/cbcentralmanagerdelegate/centralmanagerdidupdatestate(_:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerdelegate/centralmanagerdidupdatestate(_:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# centralManagerDidUpdateState(_:)

*Instance Method*

Tells the delegate the central manager’s state updated.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func centralManagerDidUpdateState(_ central: CBCentralManager)
```

## Parameters

- `central`: The central manager whose state has changed.

## Discussion

You implement this required method to ensure that the central device supports Bluetooth low energy and that it’s available to use. You should issue commands to the central manager only when the central manager’s [`state`](../cbmanager/state.md) indicates it’s powered on. A state with a value lower than [`CBManagerState.poweredOn`](../cbmanagerstate/poweredon.md) implies that scanning has stopped, which in turn disconnects any previously-connected peripherals. If the state moves below [`CBManagerState.poweredOff`](../cbmanagerstate/poweredoff.md), all [`CBPeripheral`](../cbperipheral.md) objects obtained from this central manager become invalid; you must retrieve or discover these peripherals again. For a complete list of possible states, see [`CBManagerState`](../cbmanagerstate.md).

## See Also

### Monitoring the Central Manager’s State

- [`centralManager(_:willRestoreState:)`](centralmanager(__willrestorestate_)~bce011.md) — Tells the delegate the system is about to restore the central manager.
