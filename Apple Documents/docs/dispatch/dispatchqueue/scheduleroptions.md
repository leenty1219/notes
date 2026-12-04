---
title: "DispatchQueue.SchedulerOptions"
path: /documentation/dispatch/dispatchqueue/scheduleroptions
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/scheduleroptions
kind: struct
module: Dispatch
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# DispatchQueue.SchedulerOptions

*Structure*

A set of options that affect the operation of the dispatch queue scheduler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
struct SchedulerOptions
```

## Topics

### Creating Dispatch Queue Scheduler Options

- [`init(qos:flags:group:)`](scheduleroptions/init(qos_flags_group_)~e2892b.md) — Creates a dispatch queue scheduler options instance with the given options.

### Inspecting Scheduler Options

- [`qos`](scheduleroptions/qos.md) — The dispatch queue quality of service.
- [`flags`](scheduleroptions/flags.md) — The dispatch queue work item flags.
- [`group`](scheduleroptions/group.md) — The dispatch group, if any, to use when performing actions.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scheduling Combine Publishers

- [`DispatchQueue.SchedulerTimeType`](schedulertimetype.md) — The scheduler time type used by the dispatch queue.
