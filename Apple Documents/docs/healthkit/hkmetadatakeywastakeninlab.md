---
title: "HKMetadataKeyWasTakenInLab"
path: /documentation/healthkit/hkmetadatakeywastakeninlab
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeywastakeninlab
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyWasTakenInLab

*Global Variable*

A key that indicates whether the sample was taken in a lab.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyWasTakenInLab: String
```

## Discussion

Set this key’s value to [`true`](../swift/true.md) if the sample was taken by a lab; otherwise, set it to [`false`](../swift/false.md).

## See Also

### Lab Keys

- [`HKMetadataKeyReferenceRangeLowerLimit`](hkmetadatakeyreferencerangelowerlimit.md) — A key that indicates the lower limit of the reference range for a lab result.
- [`HKMetadataKeyReferenceRangeUpperLimit`](hkmetadatakeyreferencerangeupperlimit.md) — A key that indicates the upper limit of the reference range for a lab result.
