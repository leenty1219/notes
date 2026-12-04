---
title: "remove(_:)"
path: /documentation/corebluetooth/cbperipheralmanager/remove(_:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/remove(_:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(_:)

*Instance Method*

Removes a specified published service from the local GATT database.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove(_ service: CBMutableService)
```

## Parameters

- `service`: The service you want to remove.

## Discussion

Because apps on the local peripheral device share the GATT database, more than one instance of a service may exist in the database. As a result, this method removes only the instance of the service that your app added to the database (using the [`add(_:)`](add(__)~29d7c7.md) method). If any other services contains this service, you must first remove them.

## See Also

### Adding and Removing Services

- [`add(_:)`](add(__)~29d7c7.md) — Publishes a service and any of its associated characteristics and characteristic descriptors to the local GATT database.
- [`removeAllServices()`](removeallservices().md) — Removes all published services from the local GATT database.
