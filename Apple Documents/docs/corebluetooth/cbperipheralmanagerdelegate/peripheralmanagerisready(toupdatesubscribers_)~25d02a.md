---
title: "peripheralManagerIsReady(toUpdateSubscribers:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanagerisready(toupdatesubscribers:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanagerisready(toupdatesubscribers:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralManagerIsReady(toUpdateSubscribers:)

*Instance Method*

Tells the delegate that a local peripheral device is ready to send characteristic value updates.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralManagerIsReady(toUpdateSubscribers peripheral: CBPeripheralManager)
```

## Parameters

- `peripheral`: The peripheral manager that sends characteristic value updates.

## Discussion

When a call to the [`updateValue(_:for:onSubscribedCentrals:)`](../cbperipheralmanager/updatevalue(__for_onsubscribedcentrals_)~789d68.md) method fails because the underlying queue used to transmit the updated characteristic value is full, Core Bluetooth calls the [`peripheralManagerIsReady(toUpdateSubscribers:)`](peripheralmanagerisready(toupdatesubscribers_)~25d02a.md) method when more space in the transmit queue becomes available. You can then implement this delegate method to resend the value.

## See Also

### Monitoring Subscriptions to Characteristic Values

- [`peripheralManager(_:central:didSubscribeTo:)`](peripheralmanager(__central_didsubscribeto_)~395b85.md) — Tells the delegate that a remote central device subscribed to a characteristic’s value.
- [`peripheralManager(_:central:didUnsubscribeFrom:)`](peripheralmanager(__central_didunsubscribefrom_)~789f71.md) — Tells the delegate that a remote central device unsubscribed from a characteristic’s value.
