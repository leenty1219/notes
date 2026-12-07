---
title: "fetchRequest"
path: /documentation/coredata/nsasynchronousfetchrequest/fetchrequest
url: https://developer.apple.com/documentation/coredata/nsasynchronousfetchrequest/fetchrequest
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# fetchRequest

*Instance Property*

The underlying fetch request that is executed asynchronously.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var fetchRequest: NSFetchRequest<ResultType> { get }
```

## See Also

### Preparing a Request

- [`completionBlock`](completionblock.md) — The block that is executed when the fetch request has completed.
- [`estimatedResultCount`](estimatedresultcount.md) — A configuration parameter that assists Core Data with scheduling the asynchronous fetch request.
