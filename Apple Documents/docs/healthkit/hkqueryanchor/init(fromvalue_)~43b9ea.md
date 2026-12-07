---
title: "init(fromValue:)"
path: /documentation/healthkit/hkqueryanchor/init(fromvalue:)
url: https://developer.apple.com/documentation/healthkit/hkqueryanchor/init(fromvalue:)
kind: init
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(fromValue:)

*Initializer*

Returns an anchor object from the provided anchor value.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(fromValue value: Int)
```

## Parameters

- `value`: An anchor value.

## Return Value

An anchored object corresponding to the same sample as the anchor value.

## Discussion

Prior to iOS 9.0, anchored object queries used anchor values to track the last sample returned by a previous query. Use this method to convert those anchor values into anchor objects.

## See Also

### Related Documentation

- [`init(type:predicate:anchor:limit:resultsHandler:)`](../hkanchoredobjectquery/init(type_predicate_anchor_limit_resultshandler_)~d23783.md) — Initializes a new anchored object query.
- [`init(type:predicate:anchor:limit:completionHandler:)`](../hkanchoredobjectquery/init(type_predicate_anchor_limit_completionhandler_)~94aa1f.md) — Initializes a new anchored object query. *(deprecated)*
