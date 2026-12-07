---
title: "characteristics"
path: /documentation/corebluetooth/cbmutableservice/characteristics
url: https://developer.apple.com/documentation/corebluetooth/cbmutableservice/characteristics
kind: property
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# characteristics

*Instance Property*

A list of characteristics of a service.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var characteristics: [CBCharacteristic]? { get set }
```

## Discussion

An array containing [`CBCharacteristic`](../cbcharacteristic.md) objects that represent a service’s characteristics. Characteristics provide further details about a peripheral’s service. For example, a heart rate service may contain one characteristic that describes the intended body location of the device’s heart rate sensor, while another characteristic transmits heart rate measurement data.

## See Also

### Managing a Mutable Service

- [`includedServices`](includedservices.md) — A list of included services.
