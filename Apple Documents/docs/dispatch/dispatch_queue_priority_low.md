---
title: "DISPATCH_QUEUE_PRIORITY_LOW"
path: /documentation/dispatch/dispatch_queue_priority_low
url: https://developer.apple.com/documentation/dispatch/dispatch_queue_priority_low
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_QUEUE_PRIORITY_LOW

*Global Variable*

Tasks run at a low priority, which is equivalent to the utility quality-of-service level.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_QUEUE_PRIORITY_LOW: Int32 { get }
```

## Discussion

Use quality-of-service constants instead. This constant maps to the `QOS_CLASS_UTILITY` class.

Items dispatched to the queue run at low priority; the queue is scheduled for execution after all default priority and high priority queues have been scheduled.

## See Also

### Priorities

- [`DISPATCH_QUEUE_PRIORITY_HIGH`](dispatch_queue_priority_high.md) — Tasks run at the highest priority, which is equivalent to the user-initiated quality-of-service level.
- [`DISPATCH_QUEUE_PRIORITY_DEFAULT`](dispatch_queue_priority_default.md) — Tasks run at the default priority, which is equivalent to the default quality-of-service.
- [`DISPATCH_QUEUE_PRIORITY_BACKGROUND`](dispatch_queue_priority_background.md) — Tasks run at the background priority, which is equivalent to the background quality-of-service level.
