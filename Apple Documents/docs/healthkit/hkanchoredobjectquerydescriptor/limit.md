---
title: "limit"
path: /documentation/healthkit/hkanchoredobjectquerydescriptor/limit
url: https://developer.apple.com/documentation/healthkit/hkanchoredobjectquerydescriptor/limit
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# limit

*Instance Property*

The maximum number of samples that the query returns.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
var limit: Int?
```

## Discussion

If the limit is `nil`, the system returns all matching samples in the HealthKit store.

## See Also

### Accessing Query Properties

- [`predicates`](predicates.md) — A predicate that limits the results that the query returns.
- [`anchor`](anchor.md) — An anchor that a previous anchored object query returned.
