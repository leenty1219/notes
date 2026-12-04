---
title: "HKMetadataKeyHeartRateSensorLocation"
path: /documentation/healthkit/hkmetadatakeyheartratesensorlocation
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyheartratesensorlocation
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyHeartRateSensorLocation

*Global Variable*

The location where a specific heart rate reading was taken.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyHeartRateSensorLocation: String
```

## Discussion

This key takes an [`NSNumber`](../foundation/nsnumber.md) containing an [`HKHeartRateSensorLocation`](hkheartratesensorlocation.md) as its value.

## Topics

### Valid Locations

- [`HKHeartRateSensorLocation`](hkheartratesensorlocation.md) — Constants that indicate where on the body the heart rate sensor is located.

## See Also

### Metadata Keys

- [`HKMetadataKeyHeartRateMotionContext`](hkmetadatakeyheartratemotioncontext.md) — The user’s activity level when the heart rate sample was measured.
