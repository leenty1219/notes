---
title: "peripheralManager(_:central:didSubscribeTo:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:central:didsubscribeto:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:central:didsubscribeto:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralManager(_:central:didSubscribeTo:)

*Instance Method*

Tells the delegate that a remote central device subscribed to a characteristic’s value.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralManager(_ peripheral: CBPeripheralManager, central: CBCentral, didSubscribeTo characteristic: CBCharacteristic)
```

## Parameters

- `peripheral`: The peripheral manager connected to the remote central.
- `central`: The remote central device that subscribed to the characteristic’s value.
- `characteristic`: The characteristic subscribed to.

## Discussion

Core Bluetooth invokes this method when a remote central device subscribes to the value of one of the local peripheral’s characteristics, by enabling notifications or indications on the characteristic’s value. When called, start sending the subscribed central updates as the characteristic’s value changes. To send updated characteristic values to subscribed centrals, use the [`updateValue(_:for:onSubscribedCentrals:)`](../cbperipheralmanager/updatevalue(__for_onsubscribedcentrals_)~789d68.md) method of the [`CBPeripheralManager`](../cbperipheralmanager.md) class.

## See Also

### Monitoring Subscriptions to Characteristic Values

- [`peripheralManager(_:central:didUnsubscribeFrom:)`](peripheralmanager(__central_didunsubscribefrom_)~789f71.md) — Tells the delegate that a remote central device unsubscribed from a characteristic’s value.
- [`peripheralManagerIsReady(toUpdateSubscribers:)`](peripheralmanagerisready(toupdatesubscribers_)~25d02a.md) — Tells the delegate that a local peripheral device is ready to send characteristic value updates.
