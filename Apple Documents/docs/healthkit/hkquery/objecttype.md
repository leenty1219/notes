---
title: "objectType"
path: /documentation/healthkit/hkquery/objecttype
url: https://developer.apple.com/documentation/healthkit/hkquery/objecttype
kind: property
module: HealthKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.2+"
---

# objectType

*Instance Property*

The type of objects being queried.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.2+

```swift
var objectType: HKObjectType? { get }
```

## Discussion

Not all queries return objects of the specified type; however, they all use the object type to filter their results. For example, source queries return a set of data sources that have saved objects with a matching type, while statistics queries return statistical information about the objects with a matching type.

## See Also

### Accessing properties

- [`predicate`](predicate.md) — A predicate used to filter the objects returned from the HealthKit store.
- [`sampleType`](sampletype.md) — The type of objects being queried. *(deprecated)*
