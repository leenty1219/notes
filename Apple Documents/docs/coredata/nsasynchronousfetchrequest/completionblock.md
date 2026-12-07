---
title: "completionBlock"
path: /documentation/coredata/nsasynchronousfetchrequest/completionblock
url: https://developer.apple.com/documentation/coredata/nsasynchronousfetchrequest/completionblock
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# completionBlock

*Instance Property*

The block that is executed when the fetch request has completed.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var completionBlock: NSPersistentStoreAsynchronousFetchResultCompletionBlock? { get }
```

## See Also

### Preparing a Request

- [`estimatedResultCount`](estimatedresultcount.md) — A configuration parameter that assists Core Data with scheduling the asynchronous fetch request.
- [`fetchRequest`](fetchrequest.md) — The underlying fetch request that is executed asynchronously.
