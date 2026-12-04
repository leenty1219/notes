---
title: "async(execute:)"
path: /documentation/dispatch/dispatchqueue/async(execute:)
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/async(execute:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# async(execute:)

*Instance Method*

Schedules a work item for immediate execution, and returns immediately.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func async(execute workItem: DispatchWorkItem)
```

## Parameters

- `workItem`: The work item containing the task to execute. For information on how to create this work item, see [`DispatchWorkItem`](../dispatchworkitem.md).

## See Also

### Executing Tasks Asynchronously

- [`asyncAfter(deadline:execute:)`](asyncafter(deadline_execute_)~8f098d.md) — Schedules a work item for execution at the specified time, and returns immediately.
- [`asyncAfter(deadline:qos:flags:execute:)`](asyncafter(deadline_qos_flags_execute_)~019300.md) — Schedules a block for execution using the specified attributes, and returns immediately.
- [`asyncAfter(wallDeadline:execute:)`](asyncafter(walldeadline_execute_)~b850a4.md) — Schedules a work item for execution after the specified time, and returns immediately.
- [`asyncAfter(wallDeadline:qos:flags:execute:)`](asyncafter(walldeadline_qos_flags_execute_)~81c4d3.md) — Schedules a block for execution using the specified attributes, and returns immediately.
