---
title: "HKObjectQueryNoLimit"
path: /documentation/healthkit/hkobjectquerynolimit
url: https://developer.apple.com/documentation/healthkit/hkobjectquerynolimit
kind: var
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKObjectQueryNoLimit

*Global Variable*

A value indicating that the query returns all the matching samples in the HealthKit store.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
var HKObjectQueryNoLimit: Int { get }
```

## See Also

### Creating Anchored Object Queries

- [Executing Anchored Object Queries](executing-anchored-object-queries.md) — Create and run an anchored object query.
- [`init(type:predicate:anchor:limit:resultsHandler:)`](hkanchoredobjectquery/init(type_predicate_anchor_limit_resultshandler_)~d23783.md) — Initializes a new anchored object query.
- [`init(queryDescriptors:anchor:limit:resultsHandler:)`](hkanchoredobjectquery/init(querydescriptors_anchor_limit_resultshandler_)~0062c1.md) — Creates an anchored object query that matches any of the query descriptors you provided.
- [`init(type:predicate:anchor:limit:completionHandler:)`](hkanchoredobjectquery/init(type_predicate_anchor_limit_completionhandler_)~94aa1f.md) — Initializes a new anchored object query. *(deprecated)*
