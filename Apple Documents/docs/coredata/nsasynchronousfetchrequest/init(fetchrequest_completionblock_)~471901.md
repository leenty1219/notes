---
title: "init(fetchRequest:completionBlock:)"
path: /documentation/coredata/nsasynchronousfetchrequest/init(fetchrequest:completionblock:)
url: https://developer.apple.com/documentation/coredata/nsasynchronousfetchrequest/init(fetchrequest:completionblock:)
kind: init
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(fetchRequest:completionBlock:)

*Initializer*

Initializes a new asynchronous fetch request configured with the provided fetch request and completion block.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init(fetchRequest request: NSFetchRequest<ResultType>, completionBlock blk: ((NSAsynchronousFetchResult<ResultType>) -> Void)? = nil)
```
