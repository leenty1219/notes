---
title: "rssi"
path: /documentation/corebluetooth/cbperipheral/rssi
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/rssi
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+ (deprecated 8.0), iPadOS 5.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# rssi

*Instance Property*

The Received Signal Strength Indicator (RSSI), in decibels, of the peripheral.

**Availability:** iOS 5.0+ (deprecated 8.0), iPadOS 5.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
var rssi: NSNumber? { get }
```

## Discussion

Returns a number, in decibels, that indicates the RSSI of the peripheral while connected to the central manager. You can use a connected peripheral’s RSSI property to determine the peripheral’s proximity. The default value of this property is `nil`; the first successful call to [`readRSSI()`](readrssi().md) sets its value.

## See Also

### Accessing a Peripheral’s Signal Strength

- [`readRSSI()`](readrssi().md) — Retrieves the current RSSI value for the peripheral while connected to the central manager.
