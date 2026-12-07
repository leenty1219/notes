---
title: "state"
path: /documentation/corebluetooth/cbmanager/state
url: https://developer.apple.com/documentation/corebluetooth/cbmanager/state
kind: property
module: Core Bluetooth
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# state

*Instance Property*

The current state of the manager.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var state: CBManagerState { get }
```

## Discussion

This state is initially set to [`CBManagerState.unknown`](../cbmanagerstate/unknown.md). When the state updates, the manager calls its delegate’s [`centralManagerDidUpdateState(_:)`](../cbcentralmanagerdelegate/centralmanagerdidupdatestate(__)~654b1b.md) method.

## See Also

### Accessing the Manager’s Properties

- [`CBManagerState`](../cbmanagerstate.md) — The possible states of a Core Bluetooth manager.
