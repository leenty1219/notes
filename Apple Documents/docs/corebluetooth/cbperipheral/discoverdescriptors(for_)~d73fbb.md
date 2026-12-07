---
title: "discoverDescriptors(for:)"
path: /documentation/corebluetooth/cbperipheral/discoverdescriptors(for:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/discoverdescriptors(for:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# discoverDescriptors(for:)

*Instance Method*

Discovers the descriptors of a characteristic.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func discoverDescriptors(for characteristic: CBCharacteristic)
```

## Parameters

- `characteristic`: The characteristic whose descriptors you want to discover.

## Discussion

When the peripheral discovers one or more descriptors of the specified characteristic, it calls the [`peripheral(_:didDiscoverDescriptorsFor:error:)`](../cbperipheraldelegate/peripheral(__diddiscoverdescriptorsfor_error_)~2ff3f0.md) method of its delegate object. After the peripheral discovers the descriptors of the characteristic, you can access them through the characteristic’s [`descriptors`](../cbcharacteristic/descriptors.md) property.

## See Also

### Discovering Characteristics and Descriptors

- [`discoverCharacteristics(_:for:)`](discovercharacteristics(__for_)~b2d6bc.md) — Discovers the specified characteristics of a service.
