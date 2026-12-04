---
title: "async(group:execute:)"
path: /documentation/dispatch/dispatchqueue/async(group:execute:)
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/async(group:execute:)
kind: method
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# async(group:execute:)

*Instance Method*

Schedules a work item asynchronously for execution and associates it with the specified dispatch group.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
func async(group: DispatchGroup, execute workItem: DispatchWorkItem)
```

## Parameters

- `group`: The dispatch group to associate with the work item. This parameter cannot be `NULL`.
- `workItem`: The work item containing the task to execute. For information on how to create this work item, see [`DispatchWorkItem`](../dispatchworkitem.md).

## Discussion

This method adds the work item to the group before scheduling it on the current queue.

## See Also

### Dispatching Work to Groups

- [`async(group:qos:flags:execute:)`](async(group_qos_flags_execute_)~ca269b.md) — Schedules a block asynchronously for execution and optionally associates it with a dispatch group.
