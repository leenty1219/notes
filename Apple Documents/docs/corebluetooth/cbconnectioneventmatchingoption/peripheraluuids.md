---
title: "peripheralUUIDs"
path: /documentation/corebluetooth/cbconnectioneventmatchingoption/peripheraluuids
url: https://developer.apple.com/documentation/corebluetooth/cbconnectioneventmatchingoption/peripheraluuids
kind: property
module: Core Bluetooth
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# peripheralUUIDs

*Type Property*

An array of UUID objects that represents peripherals to match.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let peripheralUUIDs: CBConnectionEventMatchingOption
```

## Discussion

A connected peer with any matching peripheral UUIDs results in a call to [`centralManager(_:connectionEventDidOccur:for:)`](../cbcentralmanagerdelegate/centralmanager(__connectioneventdidoccur_for_)~762518.md).

## See Also

### Matching Options

- [`serviceUUIDs`](serviceuuids.md) — An array that represents service identifiers to match.
