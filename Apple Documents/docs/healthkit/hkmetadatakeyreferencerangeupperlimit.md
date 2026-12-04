---
title: "HKMetadataKeyReferenceRangeUpperLimit"
path: /documentation/healthkit/hkmetadatakeyreferencerangeupperlimit
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyreferencerangeupperlimit
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyReferenceRangeUpperLimit

*Global Variable*

A key that indicates the upper limit of the reference range for a lab result.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyReferenceRangeUpperLimit: String
```

## Discussion

This key takes an [`NSNumber`](../foundation/nsnumber.md) value.

## See Also

### Lab Keys

- [`HKMetadataKeyWasTakenInLab`](hkmetadatakeywastakeninlab.md) — A key that indicates whether the sample was taken in a lab.
- [`HKMetadataKeyReferenceRangeLowerLimit`](hkmetadatakeyreferencerangelowerlimit.md) — A key that indicates the lower limit of the reference range for a lab result.
