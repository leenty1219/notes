---
title: "name"
path: /documentation/foundation/operation/name
url: https://developer.apple.com/documentation/foundation/operation/name
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# name

*Instance Property*

The name of the operation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var name: String? { get set }
```

## Discussion

Assign a name to the operation object to help identify it during debugging.

## See Also

### Getting the Operation Status

- [`isCancelled`](iscancelled.md) — A Boolean value indicating whether the operation has been cancelled
- [`isExecuting`](isexecuting.md) — A Boolean value indicating whether the operation is currently executing.
- [`isFinished`](isfinished.md) — A Boolean value indicating whether the operation has finished executing its task.
- [`isConcurrent`](isconcurrent.md) — A Boolean value indicating whether the operation executes its task asynchronously.
- [`isAsynchronous`](isasynchronous.md) — A Boolean value indicating whether the operation executes its task asynchronously.
- [`isReady`](isready.md) — A Boolean value indicating whether the operation can be performed now.
