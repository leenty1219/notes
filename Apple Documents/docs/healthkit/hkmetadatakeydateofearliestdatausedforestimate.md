---
title: "HKMetadataKeyDateOfEarliestDataUsedForEstimate"
path: /documentation/healthkit/hkmetadatakeydateofearliestdatausedforestimate
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeydateofearliestdatausedforestimate
kind: var
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# HKMetadataKeyDateOfEarliestDataUsedForEstimate

*Global Variable*

The earliest date of data used to calculate the sample’s estimated value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+

```swift
let HKMetadataKeyDateOfEarliestDataUsedForEstimate: String
```

## Discussion

This key takes a [`Date`](../foundation/date.md) value, indicating the earliest date from the data used by HealthKit to calculate the sample’s value.
