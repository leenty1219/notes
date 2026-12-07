---
title: "authorization"
path: /documentation/corebluetooth/cbmanager/authorization-swift.type.property
url: https://developer.apple.com/documentation/corebluetooth/cbmanager/authorization-swift.type.property
kind: property
module: Core Bluetooth
platforms: "iOS 13.1+, iPadOS 13.1+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# authorization

*Type Property*

The current authorization status for using Bluetooth.

**Availability:** iOS 13.1+, iPadOS 13.1+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var authorization: CBManagerAuthorization { get }
```

## Discussion

Check this property in your implementation of the delegate methods [`centralManagerDidUpdateState(_:)`](../cbcentralmanagerdelegate/centralmanagerdidupdatestate(__)~654b1b.md) and [`peripheralManagerDidUpdateState(_:)`](../cbperipheralmanagerdelegate/peripheralmanagerdidupdatestate(__)~1c7e81.md) to determine whether your app can use Core Bluetooth. You can also use it to check the app’s authorization status before creating a [`CBManager`](../cbmanager.md) instance.

The initial value of this property is [`CBManagerAuthorization.notDetermined`](../cbmanagerauthorization/notdetermined.md).

## See Also

### Determining Authorization State

- [`CBManagerAuthorization`](../cbmanagerauthorization.md) — The current authorization state of a Core Bluetooth manager.
