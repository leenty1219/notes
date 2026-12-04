---
title: "peripheralManager(_:central:didUnsubscribeFrom:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:central:didunsubscribefrom:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:central:didunsubscribefrom:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralManager(_:central:didUnsubscribeFrom:)

*Instance Method*

Tells the delegate that a remote central device unsubscribed from a characteristic’s value.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralManager(_ peripheral: CBPeripheralManager, central: CBCentral, didUnsubscribeFrom characteristic: CBCharacteristic)
```

## Parameters

- `peripheral`: The peripheral manager connected to the remote central.
- `central`: The remote central device that subscribed to the characteristic’s value.
- `characteristic`: The characteristic unsubscribed from.

## Discussion

Core Bluetooth calls this method when a remote central device unsubscribes from the value of one of the local peripheral’s characteristics, by disabling notifications or indications on the characteristic’s value. When called, stop sending the subscribed central updates of updates to the characteristic’s value.

## See Also

### Monitoring Subscriptions to Characteristic Values

- [`peripheralManager(_:central:didSubscribeTo:)`](peripheralmanager(__central_didsubscribeto_)~395b85.md) — Tells the delegate that a remote central device subscribed to a characteristic’s value.
- [`peripheralManagerIsReady(toUpdateSubscribers:)`](peripheralmanagerisready(toupdatesubscribers_)~25d02a.md) — Tells the delegate that a local peripheral device is ready to send characteristic value updates.
