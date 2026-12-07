---
title: "sync(flags:execute:)"
path: /documentation/dispatch/dispatchqueue/sync(flags:execute:)
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/sync(flags:execute:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# sync(flags:execute:)

*Instance Method*

Submits a work item for execution using the specified attributes and returns the results from that item after it finishes executing.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func sync<T>(flags: DispatchWorkItemFlags, execute work: () throws -> T) rethrows -> T
```

## Parameters

- `flags`: Additional attributes to apply when executing the block. For a list of possible values, see DispatchWorkItemFlags.
- `work`: The work item containing the work to perform. The block encapsulated by the work item should return a result, which is then returned by this method. For information on how to create this work item, see [`DispatchWorkItem`](../dispatchworkitem.md).

## Return Value

The return value of the item in the `work` parameter.

## See Also

### Executing Tasks Synchronously

- [`sync(execute:)`](sync(execute_)-2fzvo~f0bed3.md) — Submits a work item for execution on the current queue and returns after that block finishes executing.
- [`sync(execute:)`](sync(execute_)-3segw~82807e.md) — Submits a block object for execution and returns after that block finishes executing.
- [`sync(execute:)`](sync(execute_)-20xby~9ce21a.md) — Submits a work item for execution and returns the results from that item after it finishes executing.
- [`asyncAndWait(execute:)`](asyncandwait(execute_)-1udeu~cd998e.md) — Submits a work item for execution and returns only after it finishes executing.
