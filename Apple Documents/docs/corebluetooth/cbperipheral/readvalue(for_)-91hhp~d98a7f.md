---
title: "readValue(for:)"
path: /documentation/corebluetooth/cbperipheral/readvalue(for:)-91hhp
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/readvalue(for:)-91hhp
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# readValue(for:)

*Instance Method*

Retrieves the value of a specified characteristic descriptor.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func readValue(for descriptor: CBDescriptor)
```

## Parameters

- `descriptor`: The characteristic descriptor whose value you want to read.

## Discussion

When you call this method to read the value of a characteristic descriptor, the peripheral calls the [`peripheral(_:didUpdateValueFor:error:)`](../cbperipheraldelegate/peripheral(__didupdatevaluefor_error_)-1t3wm~1343ac.md) method of its delegate object. If the peripheral successfully retrieves the value of the characteristic descriptor, you can access it through the characteristic descriptor’s [`value`](../cbdescriptor/value.md) property.

## See Also

### Reading Characteristic and Descriptor Values

- [`readValue(for:)`](readvalue(for_)-6u2kr~35766b.md) — Retrieves the value of a specified characteristic.
