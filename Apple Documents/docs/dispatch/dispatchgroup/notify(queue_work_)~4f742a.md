---
title: "notify(queue:work:)"
path: /documentation/dispatch/dispatchgroup/notify(queue:work:)
url: https://developer.apple.com/documentation/dispatch/dispatchgroup/notify(queue:work:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# notify(queue:work:)

*Instance Method*

Schedules the submission of a block to a queue when all tasks in the current group have finished executing.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func notify(queue: DispatchQueue, work: DispatchWorkItem)
```

## Parameters

- `queue`: The queue to which the supplied block is submitted when the group completes.
- `work`: The work to be performed on the dispatch queue when the group is completed.

## Discussion

This function schedules a notification block to be submitted to the specified queue when all blocks associated with the dispatch group have completed. If the group is empty (no block objects are associated with the dispatch group), the notification block object is submitted immediately. When the notification block is submitted, the group is empty.

## See Also

### Adding a Completion Handler

- [`notify(qos:flags:queue:execute:)`](notify(qos_flags_queue_execute_)~4c50cf.md) — Schedules the submission of a block with the specified attributes to a queue when all tasks in the current group have finished executing.
