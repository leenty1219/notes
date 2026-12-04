---
title: "isAdvertising"
path: /documentation/corebluetooth/cbperipheralmanager/isadvertising
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/isadvertising
kind: property
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isAdvertising

*Instance Property*

A Boolean value that indicates whether the peripheral is advertising data.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isAdvertising: Bool { get }
```

## Discussion

This value is [`true`](../../swift/true.md) if the peripheral is advertising data as a result of successfully calling the [`startAdvertising(_:)`](startadvertising(__)~93a4f9.md) method. The value is [`false`](../../swift/false.md) if the peripheral is no longer advertising its data.

## See Also

### Managing Advertising

- [`startAdvertising(_:)`](startadvertising(__)~93a4f9.md) — Advertises peripheral manager data.
- [Advertising Data](../advertising-data.md)
- [`stopAdvertising()`](stopadvertising().md) — Stops advertising peripheral manager data.
