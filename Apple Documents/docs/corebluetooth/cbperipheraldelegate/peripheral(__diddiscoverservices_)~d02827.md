---
title: "peripheral(_:didDiscoverServices:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:diddiscoverservices:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:diddiscoverservices:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheral(_:didDiscoverServices:)

*Instance Method*

Tells the delegate that peripheral service discovery succeeded.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didDiscoverServices error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral to which the services belong.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method when your app calls the [`discoverServices(_:)`](../cbperipheral/discoverservices(__)~60eb6c.md) method. If the peripheral successfully discovers services, you can access them through the peripheral’s [`services`](../cbperipheral/services.md) property. If successful, the `error` parameter is `nil`. If unsuccessful, the `error` parameter returns the cause of the failure.

For more information, see [Core Bluetooth Programming Guide](https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/AboutCoreBluetooth/Introduction.html#//apple_ref/doc/uid/TP40013257).

## See Also

### Discovering Services

- [`peripheral(_:didDiscoverIncludedServicesFor:error:)`](peripheral(__diddiscoverincludedservicesfor_error_)~df0cd7.md) — Tells the delegate that discovering included services within the indicated service completed.
