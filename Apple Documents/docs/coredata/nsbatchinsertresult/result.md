---
title: "result"
path: /documentation/coredata/nsbatchinsertresult/result
url: https://developer.apple.com/documentation/coredata/nsbatchinsertresult/result
kind: property
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# result

*Instance Property*

The result of a batch-insertion request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var result: Any? { get }
```

## Discussion

Cast the result to the type corresponding to [`resultType`](resulttype.md) to inspect it. The following example shows how to inspect a result type of [`NSBatchInsertRequestResultType.statusOnly`](../nsbatchinsertrequestresulttype/statusonly.md).

```swift
let success = batchInsertResult.result as? Bool
```

## See Also

### Accessing Results

- [`resultType`](resulttype.md) — The type of result that Core Data returns from this request.
- [`NSBatchInsertRequestResultType`](../nsbatchinsertrequestresulttype.md) — Result types for a batch-insertion request.
