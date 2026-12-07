---
title: "isNotifying"
path: /documentation/corebluetooth/cbcharacteristic/isnotifying
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristic/isnotifying
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isNotifying

*Instance Property*

A Boolean value that indicates whether the characteristic is currently notifying a subscribed central of its value.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isNotifying: Bool { get }
```

## Discussion

This value is [`true`](../../swift/true.md) if you enabled notifications or indications for the characteristic by successfully calling the [`setNotifyValue(_:for:)`](../cbperipheral/setnotifyvalue(__for_)~966a85.md) method of the [`CBPeripheral`](../cbperipheral.md) class. In this case, the peripheral updates its connected central that whenever the characteristic’s value changes.

If the value of the property is [`false`](../../swift/false.md), notifications (or indications) aren’t enabled for the characteristic, and the peripheral doesn’t update its connected central when the characteristic’s value changes.

## Topics

### Related Documentation

- [`setNotifyValue(_:for:)`](../cbperipheral/setnotifyvalue(__for_)~966a85.md) — Sets notifications or indications for the value of a specified characteristic.

## See Also

### Accessing Characteristic Data

- [`value`](value.md) — The value of the characteristic.
- [`descriptors`](descriptors.md) — A list of the descriptors discovered in this characteristic.
- [`properties`](properties.md) — The properties of the characteristic.
- [`CBCharacteristicProperties`](../cbcharacteristicproperties.md) — Values that represent the possible properties of a characteristic.
- [`isBroadcasted`](isbroadcasted.md) — A Boolean value that indicates whether the characteristic the service broadcasts this characteristic.
