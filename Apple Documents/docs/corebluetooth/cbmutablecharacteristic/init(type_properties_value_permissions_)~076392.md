---
title: "init(type:properties:value:permissions:)"
path: /documentation/corebluetooth/cbmutablecharacteristic/init(type:properties:value:permissions:)
url: https://developer.apple.com/documentation/corebluetooth/cbmutablecharacteristic/init(type:properties:value:permissions:)
kind: init
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+"
---

# init(type:properties:value:permissions:)

*Initializer*

Creates a mutable characteristic with specified permissions, properties, and value.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+

```swift
init(type UUID: CBUUID, properties: CBCharacteristicProperties, value: Data?, permissions: CBAttributePermissions)
```

## Parameters

- `UUID`: A 128-bit UUID that identifies the characteristic.
- `properties`: The properties of the characteristic.
- `value`: The characteristic value to cache. If `nil`, the value is dynamic and the peripheral manager fetches it on demand.
- `permissions`: The permissions of the characteristic value.

## Return Value

A newly initialized mutable characteristic.

## Discussion

If you specify a value for the characteristic, the characteristic caches the value and sets its properties and permissions to [`read`](../cbcharacteristicproperties/read.md) and [`readable`](../cbattributepermissions/readable.md), respectively. Therefore, if you need the value of a characteristic to be writeable, or if you expect the value to change during the lifetime of the published service to which the characteristic belongs, you must specify the value as `nil`. This ensures that the characteristic treats the value dynamically. With a dynamic value, the peripheral manager requests the value whenever the peripheral manager receives a read or write request from a central. The peripheral does this by calling the [`peripheralManager(_:didReceiveRead:)`](../cbperipheralmanagerdelegate/peripheralmanager(__didreceiveread_)~9249aa.md) and [`peripheralManager(_:didReceiveWrite:)`](../cbperipheralmanagerdelegate/peripheralmanager(__didreceivewrite_)~8fee7c.md) methods of its delegate object, respectively.

For more information, see [Core Bluetooth Programming Guide](https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/AboutCoreBluetooth/Introduction.html#//apple_ref/doc/uid/TP40013257).
