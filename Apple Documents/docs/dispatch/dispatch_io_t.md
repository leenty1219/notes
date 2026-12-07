---
title: "dispatch_io_t"
path: /documentation/dispatch/dispatch_io_t
url: https://developer.apple.com/documentation/dispatch/dispatch_io_t
kind: typealias
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dispatch_io_t

*Type Alias*

A dispatch I/O channel.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias dispatch_io_t = DispatchIO
```

## Discussion

A dispatch I/O channel represents a file descriptor and the asynchronous I/O policies applied to that file descriptor. A dispatch I/O channel is a standard type of dispatch object and may be retained, released, suspended, and resumed accordingly.

## See Also

### Data Types

- [`dispatch_group_t`](dispatch_group_t.md) — A group of block objects submitted to a queue for asynchronous invocation.
- [`dispatch_object_t`](dispatch_object_t.md) — A dispatch object.
- [`dispatch_queue_attr_t`](dispatch_queue_attr_t.md) — Attributes describing the behaviors of a dispatch queue.
- [`dispatch_queue_serial_executor_t`](dispatch_queue_serial_executor_t.md)
- [`dispatch_queue_t`](dispatch_queue_t.md) — A lightweight object to which your application submits blocks for subsequent execution.
- [`dispatch_semaphore_t`](dispatch_semaphore_t.md) — A dispatch semaphore object.
