---
title: "estimatedResultCount"
path: /documentation/coredata/nsasynchronousfetchrequest/estimatedresultcount
url: https://developer.apple.com/documentation/coredata/nsasynchronousfetchrequest/estimatedresultcount
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# estimatedResultCount

*Instance Property*

A configuration parameter that assists Core Data with scheduling the asynchronous fetch request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var estimatedResultCount: Int { get set }
```

## See Also

### Preparing a Request

- [`completionBlock`](completionblock.md) — The block that is executed when the fetch request has completed.
- [`fetchRequest`](fetchrequest.md) — The underlying fetch request that is executed asynchronously.
