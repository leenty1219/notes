---
title: "asyncAfter(wallDeadline:execute:)"
path: /documentation/dispatch/dispatchqueue/asyncafter(walldeadline:execute:)
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/asyncafter(walldeadline:execute:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# asyncAfter(wallDeadline:execute:)

*Instance Method*

Schedules a work item for execution after the specified time, and returns immediately.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func asyncAfter(wallDeadline: DispatchWallTime, execute: DispatchWorkItem)
```

## Parameters

- `wallDeadline`: The time at which to schedule the work item for execution. Specifying the current time is less efficient than calling the [`async(execute:)`](async(execute_)~6a415f.md) method directly. Do not specify the value in [`distantFuture`](../dispatchwalltime/distantfuture.md); doing so is undefined.
- `execute`: The work item containing the task to execute. For information on how to create this work item, see [`DispatchWorkItem`](../dispatchworkitem.md).

## See Also

### Executing Tasks Asynchronously

- [`async(execute:)`](async(execute_)~6a415f.md) — Schedules a work item for immediate execution, and returns immediately.
- [`asyncAfter(deadline:execute:)`](asyncafter(deadline_execute_)~8f098d.md) — Schedules a work item for execution at the specified time, and returns immediately.
- [`asyncAfter(deadline:qos:flags:execute:)`](asyncafter(deadline_qos_flags_execute_)~019300.md) — Schedules a block for execution using the specified attributes, and returns immediately.
- [`asyncAfter(wallDeadline:qos:flags:execute:)`](asyncafter(walldeadline_qos_flags_execute_)~81c4d3.md) — Schedules a block for execution using the specified attributes, and returns immediately.
