---
title: "peripheral(_:didDiscoverCharacteristicsFor:error:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:diddiscovercharacteristicsfor:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:diddiscovercharacteristicsfor:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheral(_:didDiscoverCharacteristicsFor:error:)

*Instance Method*

Tells the delegate that the peripheral found characteristics for a service.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didDiscoverCharacteristicsFor service: CBService, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this information.
- `service`: The service to which the characteristics belong.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method when your app calls the [`discoverCharacteristics(_:for:)`](../cbperipheral/discovercharacteristics(__for_)~b2d6bc.md) method. If the peripheral successfully discovers the characteristics of the specified service, you can access them through the service’s [`characteristics`](../cbservice/characteristics.md) property. If successful, the `error` parameter is `nil`. If unsuccessful, the `error` parameter returns the cause of the failure.

## See Also

### Discovering Characteristics and their Descriptors

- [`peripheral(_:didDiscoverDescriptorsFor:error:)`](peripheral(__diddiscoverdescriptorsfor_error_)~2ff3f0.md) — Tells the delegate that the peripheral found descriptors for a characteristic.
