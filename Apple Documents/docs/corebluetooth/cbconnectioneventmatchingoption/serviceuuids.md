---
title: "serviceUUIDs"
path: /documentation/corebluetooth/cbconnectioneventmatchingoption/serviceuuids
url: https://developer.apple.com/documentation/corebluetooth/cbconnectioneventmatchingoption/serviceuuids
kind: property
module: Core Bluetooth
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# serviceUUIDs

*Type Property*

An array that represents service identifiers to match.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let serviceUUIDs: CBConnectionEventMatchingOption
```

## Discussion

A connected peer with any matching service UUIDs results in a call to [`centralManager(_:connectionEventDidOccur:for:)`](../cbcentralmanagerdelegate/centralmanager(__connectioneventdidoccur_for_)~762518.md).

## See Also

### Matching Options

- [`peripheralUUIDs`](peripheraluuids.md) — An array of UUID objects that represents peripherals to match.
