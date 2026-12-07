---
title: "updateValue(_:for:onSubscribedCentrals:)"
path: /documentation/corebluetooth/cbperipheralmanager/updatevalue(_:for:onsubscribedcentrals:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/updatevalue(_:for:onsubscribedcentrals:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# updateValue(_:for:onSubscribedCentrals:)

*Instance Method*

Send an updated characteristic value to one or more subscribed centrals, using a notification or indication.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func updateValue(_ value: Data, for characteristic: CBMutableCharacteristic, onSubscribedCentrals centrals: [CBCentral]?) -> Bool
```

## Parameters

- `value`: The characteristic value you want to send via a notification or indication.
- `characteristic`: The characteristic whose value has changed.
- `centrals`: A list of centrals (represented by [`CBCentral`](../cbcentral.md) objects) that have subscribed to receive updates of the characteristic’s value. If `nil`, the manager updates all subscribed centrals. The manager ignores any centrals that haven’t subscribed to the characteristic’s value.

## Return Value

This value is [`true`](../../swift/true.md) if the update is successfully sent to the subscribed central or centrals. [`false`](../../swift/false.md) if the update isn’t successfully sent because the underlying transmit queue is full.

## Discussion

You use this method to send updates of a characteristic’s value—through a notification or indication—to selected centrals that have subscribed to that characteristic’s value. If the method returns [`false`](../../swift/false.md) because the underlying transmit queue is full, the peripheral manager calls the [`peripheralManagerIsReady(toUpdateSubscribers:)`](../cbperipheralmanagerdelegate/peripheralmanagerisready(toupdatesubscribers_)~25d02a.md) method of its delegate object when more space in the transmit queue becomes available. After you receive this delegate method callback, you may resend the update.

If the length of the `value` parameter exceeds the length of the [`maximumUpdateValueLength`](../cbcentral/maximumupdatevaluelength.md) property of a subscribed [`CBCentral`](../cbcentral.md), the `value` parameter truncates accordingly.
