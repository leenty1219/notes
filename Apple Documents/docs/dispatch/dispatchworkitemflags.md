---
title: "DispatchWorkItemFlags"
path: /documentation/dispatch/dispatchworkitemflags
url: https://developer.apple.com/documentation/dispatch/dispatchworkitemflags
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchWorkItemFlags

*Structure*

A set of behaviors for a work item, such as its quality-of-service class and whether to create a barrier or spawn a new detached thread.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct DispatchWorkItemFlags
```

## Topics

### Work Item Flags

- [`assignCurrentContext`](dispatchworkitemflags/assigncurrentcontext.md) — Set the attributes of the work item to match the attributes of the current execution context.
- [`barrier`](dispatchworkitemflags/barrier.md) — Cause the work item to act as a barrier block when submitted to a concurrent queue.
- [`detached`](dispatchworkitemflags/detached.md) — Disassociate the work item’s attributes from the current execution context.
- [`enforceQoS`](dispatchworkitemflags/enforceqos.md) — Prefer the quality-of-service class associated with the block.
- [`inheritQoS`](dispatchworkitemflags/inheritqos.md) — Prefer the quality-of-service class associated with the current execution context.
- [`noQoS`](dispatchworkitemflags/noqos.md) — Execute the work item without assigning a quality-of-service class.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a Work Item

- [`init(qos:flags:block:)`](dispatchworkitem/init(qos_flags_block_)~3f0ab7.md) — Creates a new dispatch work item from an existing block and assigns it the specified quality-of-service class.
