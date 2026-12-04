---
title: "readRSSI()"
path: /documentation/corebluetooth/cbperipheral/readrssi()
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/readrssi()
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# readRSSI()

*Instance Method*

Retrieves the current RSSI value for the peripheral while connected to the central manager.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func readRSSI()
```

## Discussion

On macOS, when you call this method to retrieve the Received Signal Strength Indicator (RSSI) of the peripheral while connected to the central manager, the peripheral calls the [`peripheralDidUpdateRSSI(_:error:)`](../cbperipheraldelegate/peripheraldidupdaterssi(__error_)~828d32.md) method of its delegate object. If retrieving the RSSI value of the peripheral succeeds, you can access it through the peripheral’s [`rssi`](rssi.md) property.

On iOS and tvOS, when you call this method to retrieve the RSSI of the peripheral while connected to the central manager, the peripheral calls the [`peripheral(_:didReadRSSI:error:)`](../cbperipheraldelegate/peripheral(__didreadrssi_error_)~5f8590.md) method of its delegate object, which includes the RSSI value as a parameter.

## See Also

### Accessing a Peripheral’s Signal Strength

- [`rssi`](rssi.md) — The Received Signal Strength Indicator (RSSI), in decibels, of the peripheral. *(deprecated)*
