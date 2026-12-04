---
title: "result"
path: /documentation/coredata/nsbatchupdateresult/result
url: https://developer.apple.com/documentation/coredata/nsbatchupdateresult/result
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# result

*Instance Property*

The result of a batch-update request, either the number of updated objects, the identifiers of the updated objects, or a status value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var result: Any? { get }
```

## See Also

### Accessing Results

- [`resultType`](resulttype.md) — The type of result that Core Data returns from the request.
- [`NSBatchUpdateRequestResultType`](../nsbatchupdaterequestresulttype.md) — Result types for a batch-update request.
