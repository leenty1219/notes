---
title: "asyncAfter(wallDeadline:qos:flags:execute:)"
path: /documentation/dispatch/dispatchqueue/asyncafter(walldeadline:qos:flags:execute:)
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/asyncafter(walldeadline:qos:flags:execute:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# asyncAfter(wallDeadline:qos:flags:execute:)

*Instance Method*

Schedules a block for execution using the specified attributes, and returns immediately.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@preconcurrency func asyncAfter(wallDeadline: DispatchWallTime, qos: DispatchQoS = .unspecified, flags: DispatchWorkItemFlags = [], execute work: @escaping @Sendable () -> Void)
```

## Parameters

- `wallDeadline`: The time at which to schedule the block for execution. Specifying the current time is less efficient than calling the [`async(execute:)`](async(execute_)~6a415f.md) method directly. Do not specify the value in [`distantFuture`](../dispatchwalltime/distantfuture.md); doing so is undefined.
- `qos`: The quality-of-service class to use when executing the block. This parameter determines the priority with which the block is scheduled and executed. For a list of possible values, see [`DispatchQoS`](../dispatchqos.md).
- `flags`: Additional attributes to apply when executing the block. For a list of possible values, see [`DispatchWorkItemFlags`](../dispatchworkitemflags.md).
- `work`: The block containing the work to perform. This block has no return value and no parameters.

## See Also

### Executing Tasks Asynchronously

- [`async(execute:)`](async(execute_)~6a415f.md) — Schedules a work item for immediate execution, and returns immediately.
- [`asyncAfter(deadline:execute:)`](asyncafter(deadline_execute_)~8f098d.md) — Schedules a work item for execution at the specified time, and returns immediately.
- [`asyncAfter(deadline:qos:flags:execute:)`](asyncafter(deadline_qos_flags_execute_)~019300.md) — Schedules a block for execution using the specified attributes, and returns immediately.
- [`asyncAfter(wallDeadline:execute:)`](asyncafter(walldeadline_execute_)~b850a4.md) — Schedules a work item for execution after the specified time, and returns immediately.
