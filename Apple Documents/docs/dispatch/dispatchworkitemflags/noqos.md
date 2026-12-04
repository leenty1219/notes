---
title: "noQoS"
path: /documentation/dispatch/dispatchworkitemflags/noqos
url: https://developer.apple.com/documentation/dispatch/dispatchworkitemflags/noqos
kind: property
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# noQoS

*Type Property*

Execute the work item without assigning a quality-of-service class.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
static let noQoS: DispatchWorkItemFlags
```

## Discussion

This flag takes priority over the [`assignCurrentContext`](assigncurrentcontext.md) flag.

## See Also

### Work Item Flags

- [`assignCurrentContext`](assigncurrentcontext.md) — Set the attributes of the work item to match the attributes of the current execution context.
- [`barrier`](barrier.md) — Cause the work item to act as a barrier block when submitted to a concurrent queue.
- [`detached`](detached.md) — Disassociate the work item’s attributes from the current execution context.
- [`enforceQoS`](enforceqos.md) — Prefer the quality-of-service class associated with the block.
- [`inheritQoS`](inheritqos.md) — Prefer the quality-of-service class associated with the current execution context.
