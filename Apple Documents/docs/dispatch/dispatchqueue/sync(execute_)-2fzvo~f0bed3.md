---
title: "sync(execute:)"
path: /documentation/dispatch/dispatchqueue/sync(execute:)-2fzvo
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/sync(execute:)-2fzvo
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# sync(execute:)

*Instance Method*

Submits a work item for execution on the current queue and returns after that block finishes executing.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func sync(execute workItem: DispatchWorkItem)
```

## Parameters

- `workItem`: The dispatch work item containing the task to execute. For information on how to create this work item, see [`DispatchWorkItem`](../dispatchworkitem.md).

## See Also

### Executing Tasks Synchronously

- [`sync(execute:)`](sync(execute_)-3segw~82807e.md) — Submits a block object for execution and returns after that block finishes executing.
- [`sync(execute:)`](sync(execute_)-20xby~9ce21a.md) — Submits a work item for execution and returns the results from that item after it finishes executing.
- [`sync(flags:execute:)`](sync(flags_execute_)~c5cf99.md) — Submits a work item for execution using the specified attributes and returns the results from that item after it finishes executing.
- [`asyncAndWait(execute:)`](asyncandwait(execute_)-1udeu~cd998e.md) — Submits a work item for execution and returns only after it finishes executing.
