---
title: "dispatch_qos_class_t"
path: /documentation/dispatch/dispatch_qos_class_t
url: https://developer.apple.com/documentation/dispatch/dispatch_qos_class_t
kind: typealias
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dispatch_qos_class_t

*Type Alias*

Quality-of-service classes that specify the priorities for executing tasks.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
typedef qos_class_t dispatch_qos_class_t;
```

## See Also

### Thread Scheduling

- [`dispatch_queue_priority_t`](dispatch_queue_priority_t.md) — The execution priority for tasks in a global concurrent queue.
- [`dispatch_set_qos_class_floor`](dispatch_set_qos_class_floor.md) — Specifies the minimum quality-of-service level for a dispatch queue, source, or workloop.
