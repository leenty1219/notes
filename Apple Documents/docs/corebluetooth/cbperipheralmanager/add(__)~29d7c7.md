---
title: "add(_:)"
path: /documentation/corebluetooth/cbperipheralmanager/add(_:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/add(_:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# add(_:)

*Instance Method*

Publishes a service and any of its associated characteristics and characteristic descriptors to the local GATT database.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func add(_ service: CBMutableService)
```

## Parameters

- `service`: The service you want to publish.

## Discussion

When you add a service to the database, the peripheral manager calls the [`peripheralManager(_:didAdd:error:)`](../cbperipheralmanagerdelegate/peripheralmanager(__didadd_error_)~e5ab85.md) method of its delegate object. If the service contains any included services, you must first publish them.

## See Also

### Adding and Removing Services

- [`remove(_:)`](remove(__)~429b14.md) — Removes a specified published service from the local GATT database.
- [`removeAllServices()`](removeallservices().md) — Removes all published services from the local GATT database.
