---
title: "stopScan()"
path: /documentation/corebluetooth/cbcentralmanager/stopscan()
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/stopscan()
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stopScan()

*Instance Method*

Asks the central manager to stop scanning for peripherals.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func stopScan()
```

## See Also

### Scanning or Stopping Scans of Peripherals

- [`scanForPeripherals(withServices:options:)`](scanforperipherals(withservices_options_)~5f798d.md) — Scans for peripherals that are advertising services.
- [Peripheral Scanning Options](../peripheral-scanning-options.md) — Keys used to pass options when scanning for peripherals.
- [`isScanning`](isscanning.md) — A Boolean value that indicates whether the central is currently scanning.
