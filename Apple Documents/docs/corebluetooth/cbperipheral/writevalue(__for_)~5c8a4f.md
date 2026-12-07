---
title: "writeValue(_:for:)"
path: /documentation/corebluetooth/cbperipheral/writevalue(_:for:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/writevalue(_:for:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# writeValue(_:for:)

*Instance Method*

Writes the value of a characteristic descriptor.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func writeValue(_ data: Data, for descriptor: CBDescriptor)
```

## Parameters

- `data`: The value to write.
- `descriptor`: The descriptor containing the value to write.

## Discussion

When you call this method to write the value of a characteristic descriptor, the peripheral calls the [`peripheral(_:didWriteValueFor:error:)`](../cbperipheraldelegate/peripheral(__didwritevaluefor_error_)-1ybl3~90d865.md) method of its delegate object.

This method copies the `data` passed into the data parameter, and you can dispose of it after the method returns.

You can’t use this method to write the value of a client configuration descriptor (represented by the [`CBUUIDClientCharacteristicConfigurationString`](../cbuuidclientcharacteristicconfigurationstring.md) constant), which describes the configuration of notification or indications for a characteristic’s value. If you want to manage notifications or indications for a characteristic’s value, you must use the [`setNotifyValue(_:for:)`](setnotifyvalue(__for_)~966a85.md) method instead.

## See Also

### Writing Characteristic and Descriptor Values

- [`writeValue(_:for:type:)`](writevalue(__for_type_)~0dba7d.md) — Writes the value of a characteristic.
- [`maximumWriteValueLength(for:)`](maximumwritevaluelength(for_)~37687a.md) — The maximum amount of data, in bytes, you can send to a characteristic in a single write type.
- [`CBCharacteristicWriteType`](../cbcharacteristicwritetype.md) — Values representing the possible write types to a characteristic’s value.
