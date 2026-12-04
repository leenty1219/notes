---
title: "HKAnchoredObjectQueryNoAnchor"
path: /documentation/healthkit/hkanchoredobjectquerynoanchor
url: https://developer.apple.com/documentation/healthkit/hkanchoredobjectquerynoanchor
kind: var
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKAnchoredObjectQueryNoAnchor

*Global Variable*

An anchor that returns all of the matching samples currently in the HealthKit store.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
var HKAnchoredObjectQueryNoAnchor: Int32 { get }
```

## Discussion

> **Important**
>
>  Only use this constant to support iOS 8 (using the deprecated [`init(type:predicate:anchor:limit:completionHandler:)`](hkanchoredobjectquery/init(type_predicate_anchor_limit_completionhandler_)~94aa1f.md) method). In iOS 9 and later, use [`init(type:predicate:anchor:limit:resultsHandler:)`](hkanchoredobjectquery/init(type_predicate_anchor_limit_resultshandler_)~d23783.md) and pass `nil` instead.

Use this constant the first time you perform an anchored object query. The resulting query returns all the matching samples currently in the HealthKit store. For subsequent anchored object queries, use the anchor returned by the previous query. The resulting query returns only samples that have been added to the HealthKit store since the previous query.
