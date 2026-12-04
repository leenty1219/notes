---
title: "samplePredicates"
path: /documentation/healthkit/hkcorrelationquery/samplepredicates
url: https://developer.apple.com/documentation/healthkit/hkcorrelationquery/samplepredicates
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# samplePredicates

*Instance Property*

A dictionary whose keys are [`HKSampleType`](../hksampletype.md) instances and whose values are [`NSPredicate`](../../foundation/nspredicate.md) instances.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var samplePredicates: [HKSampleType : NSPredicate]? { get }
```

## Discussion

The query uses this dictionary to perform complex tests against the correlation’s contents. For more information, see [`init(type:predicate:samplePredicates:completion:)`](init(type_predicate_samplepredicates_completion_)~e93016.md).

## See Also

### Getting Property Data

- [`correlationType`](correlationtype.md) — The type of correlation to search for.
