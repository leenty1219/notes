---
title: "notify(queue:execute:)"
path: /documentation/dispatch/dispatchworkitem/notify(queue:execute:)
url: https://developer.apple.com/documentation/dispatch/dispatchworkitem/notify(queue:execute:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# notify(queue:execute:)

*Instance Method*

Schedules the execution of the specified work item after the completion of the current work item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func notify(queue: DispatchQueue, execute: DispatchWorkItem)
```

## Parameters

- `queue`: The queue on which to execute the work item in the `execute` parameter.
- `execute`: The work item to execute after the completion of the current work item.

## See Also

### Adding a Completion Handler

- [`notify(qos:flags:queue:execute:)`](notify(qos_flags_queue_execute_)~4c50cf.md) — Schedules the execution of the specified work item, with the specified quality-of-service, after the completion of the current work item.
