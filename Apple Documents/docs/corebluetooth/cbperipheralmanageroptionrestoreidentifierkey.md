---
title: "CBPeripheralManagerOptionRestoreIdentifierKey"
path: /documentation/corebluetooth/cbperipheralmanageroptionrestoreidentifierkey
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanageroptionrestoreidentifierkey
kind: var
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBPeripheralManagerOptionRestoreIdentifierKey

*Global Variable*

A string containing a unique identifier (UID) for the peripheral manager to instantiate.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let CBPeripheralManagerOptionRestoreIdentifierKey: String
```

## Discussion

The value associated with this key is an [`NSString`](../foundation/nsstring.md). The system uses this UID to identify a specific [`CBPeripheralManager`](cbperipheralmanager.md), so the UID must be identical across executions of the app. If your app creates multiple [`CBPeripheralManager`](cbperipheralmanager.md) instances, assign each a distinct UID to prevent state from being mixed up between them.

In scene-based apps that adopt [`UISceneDelegate`](../uikit/uiscenedelegate.md), `launchOptions` is always `nil` on launch, so `UIApplicationLaunchOptionsBluetoothPeripheralsKey` is not available to deliver identifiers. Persist the UID yourself (for example, in [`UserDefaults`](../foundation/userdefaults.md)) and pass it to [`init(delegate:queue:options:)`](cbperipheralmanager/init(delegate_queue_options_)~423c18.md) on every launch.

Providing this key causes Core Bluetooth to call [`peripheralManager(_:willRestoreState:)`](cbperipheralmanagerdelegate/peripheralmanager(__willrestorestate_)~3da833.md) with the preserved state when restoration is available. For a description of the state dictionary keys your delegate receives, see [Peripheral Manager State Restoration Options](peripheral-manager-state-restoration-options.md).

## See Also

### Initialization Options

- [`CBPeripheralManagerOptionShowPowerAlertKey`](cbperipheralmanageroptionshowpoweralertkey.md) — A Boolean value specifying whether the system should warn if Bluetooth is in the powered-off state when instantiating the peripheral manager.
