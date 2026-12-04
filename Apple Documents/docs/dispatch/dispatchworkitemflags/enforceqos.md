---
title: "enforceQoS"
path: /documentation/dispatch/dispatchworkitemflags/enforceqos
url: https://developer.apple.com/documentation/dispatch/dispatchworkitemflags/enforceqos
kind: property
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# enforceQoS

*Type Property*

Prefer the quality-of-service class associated with the block.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
static let enforceQoS: DispatchWorkItemFlags
```

## Discussion

This flag prioritizes the block’s quality-of-service class over the one associated with the current execution context, as long as doing so does not lower the quality of service.

## See Also

### Work Item Flags

- [`assignCurrentContext`](assigncurrentcontext.md) — Set the attributes of the work item to match the attributes of the current execution context.
- [`barrier`](barrier.md) — Cause the work item to act as a barrier block when submitted to a concurrent queue.
- [`detached`](detached.md) — Disassociate the work item’s attributes from the current execution context.
- [`inheritQoS`](inheritqos.md) — Prefer the quality-of-service class associated with the current execution context.
- [`noQoS`](noqos.md) — Execute the work item without assigning a quality-of-service class.
