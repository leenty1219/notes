---
title: "isScanning"
path: /documentation/corebluetooth/cbcentralmanager/isscanning
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/isscanning
kind: property
module: Core Bluetooth
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isScanning

*Instance Property*

A Boolean value that indicates whether the central is currently scanning.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isScanning: Bool { get }
```

## See Also

### Scanning or Stopping Scans of Peripherals

- [`scanForPeripherals(withServices:options:)`](scanforperipherals(withservices_options_)~5f798d.md) — Scans for peripherals that are advertising services.
- [Peripheral Scanning Options](../peripheral-scanning-options.md) — Keys used to pass options when scanning for peripherals.
- [`stopScan()`](stopscan().md) — Asks the central manager to stop scanning for peripherals.
