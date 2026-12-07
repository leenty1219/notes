---
title: "isBroadcasted"
path: /documentation/corebluetooth/cbcharacteristic/isbroadcasted
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristic/isbroadcasted
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+ (deprecated 8.0), iPadOS 5.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.13), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# isBroadcasted

*Instance Property*

A Boolean value that indicates whether the characteristic the service broadcasts this characteristic.

**Availability:** iOS 5.0+ (deprecated 8.0), iPadOS 5.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.13), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
var isBroadcasted: Bool { get }
```

## Discussion

Don’t use this deprecated property.

## See Also

### Accessing Characteristic Data

- [`value`](value.md) — The value of the characteristic.
- [`descriptors`](descriptors.md) — A list of the descriptors discovered in this characteristic.
- [`properties`](properties.md) — The properties of the characteristic.
- [`CBCharacteristicProperties`](../cbcharacteristicproperties.md) — Values that represent the possible properties of a characteristic.
- [`isNotifying`](isnotifying.md) — A Boolean value that indicates whether the characteristic is currently notifying a subscribed central of its value.
