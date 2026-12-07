---
title: "peripheralDidUpdateRSSI(_:error:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheraldidupdaterssi(_:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheraldidupdaterssi(_:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+ (deprecated 8.0), iPadOS 5.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# peripheralDidUpdateRSSI(_:error:)

*Instance Method*

Tells the delegate that retrieving the value of the peripheral’s current Received Signal Strength Indicator (RSSI) succeeded.

**Availability:** iOS 5.0+ (deprecated 8.0), iPadOS 5.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func peripheralDidUpdateRSSI(_ peripheral: CBPeripheral, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this information.
- `error`: The reason the call failed, or `nil` if no error occurred.

## Discussion

Core Bluetooth invokes this method when your app calls the [`readRSSI()`](../cbperipheral/readrssi().md) method, while the peripheral is connected to the central manager. If successful, the `error` parameter is `nil`. If unsuccessful, the `error` parameter returns the cause of the failure.

## See Also

### Retrieving a Peripheral’s RSSI Data

- [`peripheral(_:didReadRSSI:error:)`](peripheral(__didreadrssi_error_)~5f8590.md) — Tells the delegate that retrieving the value of the peripheral’s current Received Signal Strength Indicator (RSSI) succeeded.
