---
title: "OS_dispatch_queue"
path: /documentation/dispatch/os_dispatch_queue
url: https://developer.apple.com/documentation/dispatch/os_dispatch_queue
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OS_dispatch_queue

*Protocol*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
@protocol OS_dispatch_queue <OS_dispatch_object>
```

## Relationships

### Inherits From

- [`OS_dispatch_object`](os_dispatch_object.md)

### Inherited By

- [`OS_dispatch_queue_concurrent`](os_dispatch_queue_concurrent.md)
- [`OS_dispatch_queue_global`](os_dispatch_queue_global-c.protocol.md)
- [`OS_dispatch_queue_serial`](os_dispatch_queue_serial.md)
- [`OS_dispatch_queue_serial_executor`](os_dispatch_queue_serial_executor.md)
- [`OS_dispatch_workloop`](os_dispatch_workloop.md) — A dispatch queue that prioritizes the execution of tasks based on their quality-of-service level.

## See Also

### Queue Types

- [`OS_dispatch_queue_concurrent`](os_dispatch_queue_concurrent.md)
- [`OS_dispatch_queue_global`](os_dispatch_queue_global-c.protocol.md)
- [`OS_dispatch_queue_main`](os_dispatch_queue_main-c.protocol.md)
- [`OS_dispatch_queue_serial`](os_dispatch_queue_serial.md)
