---
title: "Peripheral Scanning Options"
path: /documentation/corebluetooth/peripheral-scanning-options
url: https://developer.apple.com/documentation/corebluetooth/peripheral-scanning-options
kind: collectionGroup
module: Core Bluetooth
---

# Peripheral Scanning Options

*API Collection*

Keys used to pass options when scanning for peripherals.

## Topics

### Constants

- [`CBCentralManagerScanOptionAllowDuplicatesKey`](cbcentralmanagerscanoptionallowduplicateskey.md) — A Boolean value that specifies whether the scan should run without duplicate filtering.
- [`CBCentralManagerScanOptionSolicitedServiceUUIDsKey`](cbcentralmanagerscanoptionsolicitedserviceuuidskey.md) — An array of service UUIDs that you want to scan for.

## See Also

### Scanning or Stopping Scans of Peripherals

- [`scanForPeripherals(withServices:options:)`](cbcentralmanager/scanforperipherals(withservices_options_)~5f798d.md) — Scans for peripherals that are advertising services.
- [`stopScan()`](cbcentralmanager/stopscan().md) — Asks the central manager to stop scanning for peripherals.
- [`isScanning`](cbcentralmanager/isscanning.md) — A Boolean value that indicates whether the central is currently scanning.
