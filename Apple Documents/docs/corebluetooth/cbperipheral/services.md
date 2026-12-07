---
title: "services"
path: /documentation/corebluetooth/cbperipheral/services
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/services
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# services

*Instance Property*

A list of a peripheral’s discovered services.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var services: [CBService]? { get }
```

## Discussion

Returns an array of services (represented by [`CBService`](../cbservice.md) objects) that successful call to the [`discoverServices(_:)`](discoverservices(__)~60eb6c.md) method discovered. If you haven’t yet called the [`discoverServices(_:)`](discoverservices(__)~60eb6c.md) method to discover the services of the peripheral, or if there was an error in doing so, the value of this property is `nil`.

## See Also

### Discovering Services

- [`discoverServices(_:)`](discoverservices(__)~60eb6c.md) — Discovers the specified services of the peripheral.
- [`discoverIncludedServices(_:for:)`](discoverincludedservices(__for_)~d1e73d.md) — Discovers the specified included services of a previously-discovered service.
