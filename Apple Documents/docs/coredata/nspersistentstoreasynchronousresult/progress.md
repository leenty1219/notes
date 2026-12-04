---
title: "progress"
path: /documentation/coredata/nspersistentstoreasynchronousresult/progress
url: https://developer.apple.com/documentation/coredata/nspersistentstoreasynchronousresult/progress
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# progress

*Instance Property*

An object that reports progress for the asynchronous fetch request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var progress: Progress? { get }
```

## See Also

### Inspecting the Result

- [`managedObjectContext`](managedobjectcontext.md) — The managed object context for the result.
- [`operationError`](operationerror.md) — An error that contains details if the asynchronous fetch request fails.
