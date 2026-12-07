---
title: "predicate"
path: /documentation/healthkit/hkquerydescriptor/predicate
url: https://developer.apple.com/documentation/healthkit/hkquerydescriptor/predicate
kind: property
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# predicate

*Instance Property*

The predicate that filters samples matching this descriptor.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+

```swift
@NSCopying var predicate: NSPredicate? { get }
```

## Discussion

If the predicate is `nil`, the descriptor matches all samples of the data type specified by the [`sampleType`](sampletype.md) property.

## See Also

### Accessing Descriptor Data

- [`sampleType`](sampletype.md) — The data type of samples that match this descriptor.
