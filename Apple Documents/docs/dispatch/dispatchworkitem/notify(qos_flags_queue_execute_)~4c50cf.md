---
title: "notify(qos:flags:queue:execute:)"
path: /documentation/dispatch/dispatchworkitem/notify(qos:flags:queue:execute:)
url: https://developer.apple.com/documentation/dispatch/dispatchworkitem/notify(qos:flags:queue:execute:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# notify(qos:flags:queue:execute:)

*Instance Method*

Schedules the execution of the specified work item, with the specified quality-of-service, after the completion of the current work item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func notify(qos: DispatchQoS = .unspecified, flags: DispatchWorkItemFlags = [], queue: DispatchQueue, execute: @escaping () -> Void)
```

## Parameters

- `qos`: The quality-of-service class to use when prioritizing the work item’s execution. For a list of possible values, see [`DispatchQoS`](../dispatchqos.md).
- `flags`: Configuration flags for the work item. For a list of possible values, see [`DispatchWorkItemFlags`](../dispatchworkitemflags.md).
- `queue`: The queue on which to execute the work item in the execute parameter.
- `execute`: The work item to execute after the completion of the current work item.

## See Also

### Adding a Completion Handler

- [`notify(queue:execute:)`](notify(queue_execute_)~0f2bc1.md) — Schedules the execution of the specified work item after the completion of the current work item.
