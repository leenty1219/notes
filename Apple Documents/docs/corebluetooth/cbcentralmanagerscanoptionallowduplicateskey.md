---
title: "CBCentralManagerScanOptionAllowDuplicatesKey"
path: /documentation/corebluetooth/cbcentralmanagerscanoptionallowduplicateskey
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerscanoptionallowduplicateskey
kind: var
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBCentralManagerScanOptionAllowDuplicatesKey

*Global Variable*

A Boolean value that specifies whether the scan should run without duplicate filtering.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
let CBCentralManagerScanOptionAllowDuplicatesKey: String
```

## Discussion

The value for this key is an [`NSNumber`](../foundation/nsnumber.md) object. If [`true`](../swift/true.md), the central disables filtering and generates a discovery event each time it receives an advertising packet from the peripheral. If [`false`](../swift/false.md) (the default), the central coalesces multiple discoveries of the same peripheral into a single discovery event.

> **Important**
>
>  Disabling this filtering can have an adverse effect on battery life; use it only if necessary.

## See Also

### Constants

- [`CBCentralManagerScanOptionSolicitedServiceUUIDsKey`](cbcentralmanagerscanoptionsolicitedserviceuuidskey.md) — An array of service UUIDs that you want to scan for.
