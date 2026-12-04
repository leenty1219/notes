---
title: "cancelPerformSelectors(withTarget:)"
path: /documentation/foundation/runloop/cancelperformselectors(withtarget:)
url: https://developer.apple.com/documentation/foundation/runloop/cancelperformselectors(withtarget:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cancelPerformSelectors(withTarget:)

*Instance Method*

Cancels all outstanding ordered performs scheduled with a given target.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cancelPerformSelectors(withTarget target: Any)
```

## Parameters

- `target`: The previously-specified target.

## Discussion

This method cancels the previously scheduled messages associated with the target, ignoring the selector and argument of the scheduled operation. This is in contrast to [`cancelPerform(_:target:argument:)`](cancelperform(__target_argument_)~5703a5.md), which requires you to match the selector and argument as well as the target. This method removes the perform requests for the object from all modes of the run loop.

## See Also

### Scheduling and Canceling Tasks

- [`perform(_:)`](perform(__)~91d546.md) — Schedules a block that the run loop invokes.
- [`perform(inModes:block:)`](perform(inmodes_block_)~22e863.md) — Schedules a block that the run loop invokes when it’s running in any of the specified modes.
- [`perform(_:target:argument:order:modes:)`](perform(__target_argument_order_modes_)~2af6ac.md) — Schedules the sending of a message on the receiver.
- [`cancelPerform(_:target:argument:)`](cancelperform(__target_argument_)~5703a5.md) — Cancels the sending of a previously scheduled message.
