---
title: "DISPATCH_QUEUE_PRIORITY_DEFAULT"
path: /documentation/dispatch/dispatch_queue_priority_default
url: https://developer.apple.com/documentation/dispatch/dispatch_queue_priority_default
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_QUEUE_PRIORITY_DEFAULT

*Global Variable*

Tasks run at the default priority, which is equivalent to the default quality-of-service.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_QUEUE_PRIORITY_DEFAULT: Int32 { get }
```

## Discussion

Use quality-of-service constants instead. This constant maps to the `QOS_CLASS_DEFAULT` class.

Items dispatched to the queue run at the default priority; the queue is scheduled for execution after all high priority queues have been scheduled, but before any low priority queues have been scheduled.

## See Also

### Priorities

- [`DISPATCH_QUEUE_PRIORITY_HIGH`](dispatch_queue_priority_high.md) — Tasks run at the highest priority, which is equivalent to the user-initiated quality-of-service level.
- [`DISPATCH_QUEUE_PRIORITY_LOW`](dispatch_queue_priority_low.md) — Tasks run at a low priority, which is equivalent to the utility quality-of-service level.
- [`DISPATCH_QUEUE_PRIORITY_BACKGROUND`](dispatch_queue_priority_background.md) — Tasks run at the background priority, which is equivalent to the background quality-of-service level.
