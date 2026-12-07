---
title: "operationError"
path: /documentation/coredata/nspersistentstoreasynchronousresult/operationerror
url: https://developer.apple.com/documentation/coredata/nspersistentstoreasynchronousresult/operationerror
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# operationError

*Instance Property*

An error that contains details if the asynchronous fetch request fails.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var operationError: (any Error)? { get }
```

## See Also

### Inspecting the Result

- [`managedObjectContext`](managedobjectcontext.md) — The managed object context for the result.
- [`progress`](progress.md) — An object that reports progress for the asynchronous fetch request.
