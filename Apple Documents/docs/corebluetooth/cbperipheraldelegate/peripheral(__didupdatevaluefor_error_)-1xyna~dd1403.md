---
title: "peripheral(_:didUpdateValueFor:error:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didupdatevaluefor:error:)-1xyna
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didupdatevaluefor:error:)-1xyna
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheral(_:didUpdateValueFor:error:)

*Instance Method*

Tells the delegate that retrieving the specified characteristic’s value succeeded, or that the characteristic’s value changed.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didUpdateValueFor characteristic: CBCharacteristic, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this information.
- `characteristic`: The characteristic containing the value.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method when your app calls the [`readValue(for:)`](../cbperipheral/readvalue(for_)-6u2kr~35766b.md) method. A peripheral also invokes this method to notify your app of a change to the value of the characteristic for which the app previously enabled notifications by calling [`setNotifyValue(_:for:)`](../cbperipheral/setnotifyvalue(__for_)~966a85.md). If successful, the `error` parameter is `nil`. If unsuccessful, the `error` parameter returns the cause of the failure.

## See Also

### Retrieving Characteristic and Descriptor Values

- [`peripheral(_:didUpdateValueFor:error:)`](peripheral(__didupdatevaluefor_error_)-1t3wm~1343ac.md) — Tells the delegate that retrieving a specified characteristic descriptor’s value succeeded.
