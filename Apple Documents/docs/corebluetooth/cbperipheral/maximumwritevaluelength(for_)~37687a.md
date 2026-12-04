---
title: "maximumWriteValueLength(for:)"
path: /documentation/corebluetooth/cbperipheral/maximumwritevaluelength(for:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/maximumwritevaluelength(for:)
kind: method
module: Core Bluetooth
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# maximumWriteValueLength(for:)

*Instance Method*

The maximum amount of data, in bytes, you can send to a characteristic in a single write type.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func maximumWriteValueLength(for type: CBCharacteristicWriteType) -> Int
```

## Parameters

- `type`: The characteristic write type to inspect.

## See Also

### Writing Characteristic and Descriptor Values

- [`writeValue(_:for:type:)`](writevalue(__for_type_)~0dba7d.md) — Writes the value of a characteristic.
- [`writeValue(_:for:)`](writevalue(__for_)~5c8a4f.md) — Writes the value of a characteristic descriptor.
- [`CBCharacteristicWriteType`](../cbcharacteristicwritetype.md) — Values representing the possible write types to a characteristic’s value.
