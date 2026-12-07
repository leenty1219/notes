---
title: "limit"
path: /documentation/healthkit/hksamplequery/limit
url: https://developer.apple.com/documentation/healthkit/hksamplequery/limit
kind: property
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# limit

*Instance Property*

The maximum number of samples that this query returns.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
var limit: Int { get }
```

## Discussion

This property’s value sets the maximum number of samples that the query returns upon completion.

If you are specifically interested in retrieving only new samples (samples added since the last query), consider using an [`HKAnchoredObjectQuery`](../hkanchoredobjectquery.md) query instead.

## See Also

### Getting Property Data

- [`sortDescriptors`](sortdescriptors.md) — The sort descriptors that specify the order of the results returned by this query.
