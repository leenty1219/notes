---
title: "peripheral(_:didWriteValueFor:error:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didwritevaluefor:error:)-4f5ea
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didwritevaluefor:error:)-4f5ea
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheral(_:didWriteValueFor:error:)

*Instance Method*

Tells the delegate that the peripheral successfully set a value for the characteristic.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didWriteValueFor characteristic: CBCharacteristic, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this information.
- `characteristic`: The characteristic containing the value.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method only when your app calls the [`writeValue(_:for:type:)`](../cbperipheral/writevalue(__for_type_)~0dba7d.md) method with the [`CBCharacteristicWriteType.withResponse`](../cbcharacteristicwritetype/withresponse.md) constant specified as the write type. If successful, the `error` parameter is `nil`. If unsuccessful, the `error` parameter returns the cause of the failure.

## See Also

### Writing Characteristic and Descriptor Values

- [`peripheral(_:didWriteValueFor:error:)`](peripheral(__didwritevaluefor_error_)-1ybl3~90d865.md) — Tells the delegate that the peripheral successfully set a value for the descriptor.
- [`peripheralIsReady(toSendWriteWithoutResponse:)`](peripheralisready(tosendwritewithoutresponse_)~3bda39.md) — Tells the delegate that a peripheral is again ready to send characteristic updates.
