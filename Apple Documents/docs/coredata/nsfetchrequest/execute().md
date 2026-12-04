---
title: "execute()"
path: /documentation/coredata/nsfetchrequest/execute()
url: https://developer.apple.com/documentation/coredata/nsfetchrequest/execute()
kind: method
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# execute()

*Instance Method*

Executes the fetch request against the managed object context that is associated with the current queue.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func execute() throws -> [ResultType]
```

## Discussion

Calling `execute` on an [`NSFetchRequest`](../nsfetchrequest.md) will cause the [`NSFetchRequest`](../nsfetchrequest.md) to run against the managed object context ([`NSManagedObjectContext`](../nsmanagedobjectcontext.md)) that is associated with the queue on which the `execute` is called.
