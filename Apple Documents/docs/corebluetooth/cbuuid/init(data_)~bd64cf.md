---
title: "init(data:)"
path: /documentation/corebluetooth/cbuuid/init(data:)
url: https://developer.apple.com/documentation/corebluetooth/cbuuid/init(data:)
kind: init
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(data:)

*Initializer*

Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID data container.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(data theData: Data)
```

## Parameters

- `theData`: Data containing a 16-, 32-, or 128-bit UUID.

## Return Value

A new [`CBUUID`](../cbuuid.md) object for the specified UUID data.

## Discussion

This method is useful when handling the UUID of a Bluetooth attribute in raw bytes.

## See Also

### Creating New CBUUID Objects

- [`init(string:)`](init(string_)~61b880.md) — Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID string.
- [`init(cfuuid:)`](init(cfuuid_)-3h0ry~c29eda.md) — Creates a Core Bluetooth UUID object from a Core Foundation UUID object. *(deprecated)*
- [`init(nsuuid:)`](init(nsuuid_)-2amob~4ab808.md) — Creates a Core Bluetooth UUID object from a Foundation UUID object.
