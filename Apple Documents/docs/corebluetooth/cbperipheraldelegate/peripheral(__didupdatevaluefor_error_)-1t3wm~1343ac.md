---
title: "peripheral(_:didUpdateValueFor:error:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didupdatevaluefor:error:)-1t3wm
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didupdatevaluefor:error:)-1t3wm
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheral(_:didUpdateValueFor:error:)

*Instance Method*

Tells the delegate that retrieving a specified characteristic descriptor’s value succeeded.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didUpdateValueFor descriptor: CBDescriptor, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this information.
- `descriptor`: The characteristic descriptor containing the value.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method when your app calls the [`readValue(for:)`](../cbperipheral/readvalue(for_)-91hhp~d98a7f.md) method. If successful, the `error` parameter is `nil`. If unsuccessful, the `error` parameter returns the cause of the failure.

## See Also

### Retrieving Characteristic and Descriptor Values

- [`peripheral(_:didUpdateValueFor:error:)`](peripheral(__didupdatevaluefor_error_)-1xyna~dd1403.md) — Tells the delegate that retrieving the specified characteristic’s value succeeded, or that the characteristic’s value changed.
