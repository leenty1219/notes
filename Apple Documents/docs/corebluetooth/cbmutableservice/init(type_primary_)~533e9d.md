---
title: "init(type:primary:)"
path: /documentation/corebluetooth/cbmutableservice/init(type:primary:)
url: https://developer.apple.com/documentation/corebluetooth/cbmutableservice/init(type:primary:)
kind: init
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+"
---

# init(type:primary:)

*Initializer*

Creates a newly initialized mutable service specified by UUID and service type.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+

```swift
init(type UUID: CBUUID, primary isPrimary: Bool)
```

## Parameters

- `UUID`: A 128-bit UUID that identifies the service.
- `isPrimary`: A Boolean value that indicates whether the type of service is primary or secondary. If the value is [`true`](../../swift/true.md), the type of service is primary. If the value is [`false`](../../swift/false.md), the type of service is secondary.

## Return Value

A newly initialized mutable service.

## Discussion

For more information, see [Core Bluetooth Programming Guide](https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/AboutCoreBluetooth/Introduction.html#//apple_ref/doc/uid/TP40013257).
