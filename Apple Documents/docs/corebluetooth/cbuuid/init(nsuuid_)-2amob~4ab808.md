---
title: "init(nsuuid:)"
path: /documentation/corebluetooth/cbuuid/init(nsuuid:)-2amob
url: https://developer.apple.com/documentation/corebluetooth/cbuuid/init(nsuuid:)-2amob
kind: init
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(nsuuid:)

*Initializer*

Creates a Core Bluetooth UUID object from a Foundation UUID object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(nsuuid theUUID: UUID)
```

## Parameters

- `theUUID`: A UUID represented by an [`NSUUID`](../../foundation/nsuuid.md) object.

## Return Value

A new [`CBUUID`](../cbuuid.md) object for the specified UUID.

## See Also

### Creating New CBUUID Objects

- [`init(string:)`](init(string_)~61b880.md) — Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID string.
- [`init(data:)`](init(data_)~bd64cf.md) — Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID data container.
- [`init(cfuuid:)`](init(cfuuid_)-3h0ry~c29eda.md) — Creates a Core Bluetooth UUID object from a Core Foundation UUID object. *(deprecated)*
