---
title: "peripheralManagerDidStartAdvertising(_:error:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanagerdidstartadvertising(_:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanagerdidstartadvertising(_:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralManagerDidStartAdvertising(_:error:)

*Instance Method*

Tells the delegate the peripheral manager started advertising the local peripheral device’s data.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralManagerDidStartAdvertising(_ peripheral: CBPeripheralManager, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral manager that is starting advertising.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth calls this method when your app calls the [`startAdvertising(_:)`](../cbperipheralmanager/startadvertising(__)~93a4f9.md) method to advertise the local peripheral device’s data. If successful, the `error` parameter is `nil`. If a problem prevents advertising the data, the `error` parameter returns the cause of the failure.
