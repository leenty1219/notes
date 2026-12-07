---
title: "peripheralIsReady(toSendWriteWithoutResponse:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheralisready(tosendwritewithoutresponse:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheralisready(tosendwritewithoutresponse:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralIsReady(toSendWriteWithoutResponse:)

*Instance Method*

Tells the delegate that a peripheral is again ready to send characteristic updates.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralIsReady(toSendWriteWithoutResponse peripheral: CBPeripheral)
```

## Parameters

- `peripheral`: The peripheral providing this update.

## Discussion

The peripheral calls this delegate method after a failed call to [`writeValue(_:for:type:)`](../cbperipheral/writevalue(__for_type_)~0dba7d.md), once `peripheral` is ready to send characteristic value updates.

## See Also

### Writing Characteristic and Descriptor Values

- [`peripheral(_:didWriteValueFor:error:)`](peripheral(__didwritevaluefor_error_)-4f5ea~b6cb79.md) — Tells the delegate that the peripheral successfully set a value for the characteristic.
- [`peripheral(_:didWriteValueFor:error:)`](peripheral(__didwritevaluefor_error_)-1ybl3~90d865.md) — Tells the delegate that the peripheral successfully set a value for the descriptor.
