---
title: "HKMetadataKeyBodyTemperatureSensorLocation"
path: /documentation/healthkit/hkmetadatakeybodytemperaturesensorlocation
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeybodytemperaturesensorlocation
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyBodyTemperatureSensorLocation

*Global Variable*

The location where a specific body temperature reading was taken.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyBodyTemperatureSensorLocation: String
```

## Discussion

This key takes an [`NSNumber`](../foundation/nsnumber.md) object whose value is [`HKBodyTemperatureSensorLocation`](hkbodytemperaturesensorlocation.md).

## Topics

### Valid Locations

- [`HKBodyTemperatureSensorLocation`](hkbodytemperaturesensorlocation.md) — Constants that indicate where on the body a temperature reading was taken.
