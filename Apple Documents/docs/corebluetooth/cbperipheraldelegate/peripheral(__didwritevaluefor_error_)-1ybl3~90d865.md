---
title: "peripheral(_:didWriteValueFor:error:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didwritevaluefor:error:)-1ybl3
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didwritevaluefor:error:)-1ybl3
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheral(_:didWriteValueFor:error:)

*Instance Method*

Tells the delegate that the peripheral successfully set a value for the descriptor.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didWriteValueFor descriptor: CBDescriptor, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this information.
- `descriptor`: The characteristic descriptor containing the value.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method when your app calls the [`writeValue(_:for:)`](../cbperipheral/writevalue(__for_)~5c8a4f.md) method. If successful, the `error` parameter is `nil`. If unsuccessful, the `error` parameter returns the cause of the failure.

## See Also

### Writing Characteristic and Descriptor Values

- [`peripheral(_:didWriteValueFor:error:)`](peripheral(__didwritevaluefor_error_)-4f5ea~b6cb79.md) — Tells the delegate that the peripheral successfully set a value for the characteristic.
- [`peripheralIsReady(toSendWriteWithoutResponse:)`](peripheralisready(tosendwritewithoutresponse_)~3bda39.md) — Tells the delegate that a peripheral is again ready to send characteristic updates.
