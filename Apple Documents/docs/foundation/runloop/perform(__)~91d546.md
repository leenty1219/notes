---
title: "perform(_:)"
path: /documentation/foundation/runloop/perform(_:)
url: https://developer.apple.com/documentation/foundation/runloop/perform(_:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# perform(_:)

*Instance Method*

Schedules a block that the run loop invokes.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func perform(_ block: @escaping @Sendable () -> Void)
```

## Parameters

- `block`: A block that the run loop invokes.

## See Also

### Scheduling and Canceling Tasks

- [`perform(inModes:block:)`](perform(inmodes_block_)~22e863.md) — Schedules a block that the run loop invokes when it’s running in any of the specified modes.
- [`perform(_:target:argument:order:modes:)`](perform(__target_argument_order_modes_)~2af6ac.md) — Schedules the sending of a message on the receiver.
- [`cancelPerform(_:target:argument:)`](cancelperform(__target_argument_)~5703a5.md) — Cancels the sending of a previously scheduled message.
- [`cancelPerformSelectors(withTarget:)`](cancelperformselectors(withtarget_)~3b4003.md) — Cancels all outstanding ordered performs scheduled with a given target.
