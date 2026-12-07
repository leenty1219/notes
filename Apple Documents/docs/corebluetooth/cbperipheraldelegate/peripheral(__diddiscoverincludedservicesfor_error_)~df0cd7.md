---
title: "peripheral(_:didDiscoverIncludedServicesFor:error:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:diddiscoverincludedservicesfor:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:diddiscoverincludedservicesfor:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheral(_:didDiscoverIncludedServicesFor:error:)

*Instance Method*

Tells the delegate that discovering included services within the indicated service completed.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didDiscoverIncludedServicesFor service: CBService, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this information.
- `service`: The [`CBService`](../cbservice.md) object containing the included service.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method when your app calls the [`discoverIncludedServices(_:for:)`](../cbperipheral/discoverincludedservices(__for_)~d1e73d.md) method. If the peripheral successfully discovers services, you can access them through the service’s [`includedServices`](../cbservice/includedservices.md) property. If successful, the `error` parameter is `nil`. If unsuccessful, the `error` parameter returns the cause of the failure.

## See Also

### Discovering Services

- [`peripheral(_:didDiscoverServices:)`](peripheral(__diddiscoverservices_)~d02827.md) — Tells the delegate that peripheral service discovery succeeded.
