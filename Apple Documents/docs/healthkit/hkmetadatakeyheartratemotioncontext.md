---
title: "HKMetadataKeyHeartRateMotionContext"
path: /documentation/healthkit/hkmetadatakeyheartratemotioncontext
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyheartratemotioncontext
kind: var
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKMetadataKeyHeartRateMotionContext

*Global Variable*

The user’s activity level when the heart rate sample was measured.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
let HKMetadataKeyHeartRateMotionContext: String
```

## Discussion

This key takes an [`NSNumber`](../foundation/nsnumber.md) containing an [`HKHeartRateMotionContext`](hkheartratemotioncontext.md) as its value.

## Topics

### Valid Motion Contexts

- [`HKHeartRateMotionContext`](hkheartratemotioncontext.md) — Values that indicate the user’s level of activity when the heart rate sample was measured.

## See Also

### Related Documentation

- [`heartRate`](hkquantitytypeidentifier/heartrate.md) — A quantity sample type that measures the user’s heart rate.

### Metadata Keys

- [`HKMetadataKeyHeartRateSensorLocation`](hkmetadatakeyheartratesensorlocation.md) — The location where a specific heart rate reading was taken.
