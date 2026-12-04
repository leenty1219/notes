---
title: "value"
path: /documentation/corebluetooth/cbcharacteristic/value
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristic/value
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value

*Instance Property*

The value of the characteristic.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var value: Data? { get }
```

## Discussion

This property contains the value of the characteristic. For example, a temperature measurement characteristic of a health thermometer service may have a value that indicates a temperature in Celsius.

## See Also

### Accessing Characteristic Data

- [`descriptors`](descriptors.md) — A list of the descriptors discovered in this characteristic.
- [`properties`](properties.md) — The properties of the characteristic.
- [`CBCharacteristicProperties`](../cbcharacteristicproperties.md) — Values that represent the possible properties of a characteristic.
- [`isNotifying`](isnotifying.md) — A Boolean value that indicates whether the characteristic is currently notifying a subscribed central of its value.
- [`isBroadcasted`](isbroadcasted.md) — A Boolean value that indicates whether the characteristic the service broadcasts this characteristic.
