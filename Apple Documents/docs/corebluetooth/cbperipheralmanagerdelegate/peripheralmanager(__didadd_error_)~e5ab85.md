---
title: "peripheralManager(_:didAdd:error:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didadd:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didadd:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralManager(_:didAdd:error:)

*Instance Method*

Tells the delegate the peripheral manager published a service to the local GATT database.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralManager(_ peripheral: CBPeripheralManager, didAdd service: CBService, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral manager adding the service.
- `service`: The service added to the local GATT database.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method when your app calls the [`add(_:)`](../cbperipheralmanager/add(__)~29d7c7.md) method to publish a service to the local peripheral’s GATT database. If the service published successfully to the local database, the `error` parameter is `nil`. If unsuccessful, the `error` parameter provides the cause of the failure.
