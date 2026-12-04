---
title: "predicates"
path: /documentation/healthkit/hkanchoredobjectquerydescriptor/predicates
url: https://developer.apple.com/documentation/healthkit/hkanchoredobjectquerydescriptor/predicates
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# predicates

*Instance Property*

A predicate that limits the results that the query returns.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
var predicates: [HKSamplePredicate<Sample>] { get set }
```

## See Also

### Accessing Query Properties

- [`anchor`](anchor.md) — An anchor that a previous anchored object query returned.
- [`limit`](limit.md) — The maximum number of samples that the query returns.
