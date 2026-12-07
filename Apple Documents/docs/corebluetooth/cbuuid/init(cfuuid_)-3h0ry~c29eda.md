---
title: "init(cfuuid:)"
path: /documentation/corebluetooth/cbuuid/init(cfuuid:)-3h0ry
url: https://developer.apple.com/documentation/corebluetooth/cbuuid/init(cfuuid:)-3h0ry
kind: init
module: Core Bluetooth
platforms: "iOS 5.0+ (deprecated 9.0), iPadOS 5.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# init(cfuuid:)

*Initializer*

Creates a Core Bluetooth UUID object from a Core Foundation UUID object.

**Availability:** iOS 5.0+ (deprecated 9.0), iPadOS 5.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
init(cfuuid theUUID: CFUUID)
```

## Parameters

- `theUUID`: A UUID represented by a [`CFUUID`](../../corefoundation/cfuuid.md) object.

## Return Value

A new [`CBUUID`](../cbuuid.md) object for the specified UUID.

## See Also

### Creating New CBUUID Objects

- [`init(string:)`](init(string_)~61b880.md) — Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID string.
- [`init(data:)`](init(data_)~bd64cf.md) — Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID data container.
- [`init(nsuuid:)`](init(nsuuid_)-2amob~4ab808.md) — Creates a Core Bluetooth UUID object from a Foundation UUID object.
