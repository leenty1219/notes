---
title: "sampleType"
path: /documentation/healthkit/hkquery/sampletype
url: https://developer.apple.com/documentation/healthkit/hkquery/sampletype
kind: property
module: HealthKit
platforms: "iOS 8.0+ (deprecated 9.3), iPadOS 8.0+ (deprecated 9.3), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.2)"
---

# sampleType

*Instance Property*

The type of objects being queried.

**Availability:** iOS 8.0+ (deprecated 9.3), iPadOS 8.0+ (deprecated 9.3), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.2)

```swift
var sampleType: HKSampleType? { get }
```

## Discussion

Not all queries return objects of the specified type; however, they all use the object type to generate their results. For example, source queries return a set of data sources that have saved objects with a matching type, while statistics queries return statistical information about the objects with a matching type.

## See Also

### Accessing properties

- [`predicate`](predicate.md) — A predicate used to filter the objects returned from the HealthKit store.
- [`objectType`](objecttype.md) — The type of objects being queried.
