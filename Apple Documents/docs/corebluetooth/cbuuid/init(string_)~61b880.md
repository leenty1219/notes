---
title: "init(string:)"
path: /documentation/corebluetooth/cbuuid/init(string:)
url: https://developer.apple.com/documentation/corebluetooth/cbuuid/init(string:)
kind: init
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(string:)

*Initializer*

Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID string.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(string theString: String)
```

## Parameters

- `theString`: A string containing a 16-, 32-, or 128-bit UUID.

## Return Value

A new [`CBUUID`](../cbuuid.md) object for the specified UUID string.

## Discussion

Specify 128-bit UUIDs as a string of hexadecimal digits punctuated by hyphens, for example, 68753A44-4D6F-1226-9C60-0050E4C00067. Specify 16- or 32-bit UUIDs as a string of 4 or 8 hexadecimal digits, respectively. For an example of how to use this method, see [Services and Characteristics Are Identified by UUIDs](https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/PerformingCommonPeripheralRoleTasks/PerformingCommonPeripheralRoleTasks.html#//apple_ref/doc/uid/TP40013257-CH4-SW8) and [Create Your Own UUIDs for Custom Services and Characteristics](https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/PerformingCommonPeripheralRoleTasks/PerformingCommonPeripheralRoleTasks.html#//apple_ref/doc/uid/TP40013257-CH4-SW9).

For more information, see [Core Bluetooth Programming Guide](https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/AboutCoreBluetooth/Introduction.html#//apple_ref/doc/uid/TP40013257).

## See Also

### Creating New CBUUID Objects

- [`init(data:)`](init(data_)~bd64cf.md) — Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID data container.
- [`init(cfuuid:)`](init(cfuuid_)-3h0ry~c29eda.md) — Creates a Core Bluetooth UUID object from a Core Foundation UUID object. *(deprecated)*
- [`init(nsuuid:)`](init(nsuuid_)-2amob~4ab808.md) — Creates a Core Bluetooth UUID object from a Foundation UUID object.
