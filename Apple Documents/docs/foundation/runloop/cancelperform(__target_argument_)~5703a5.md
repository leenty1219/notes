---
title: "cancelPerform(_:target:argument:)"
path: /documentation/foundation/runloop/cancelperform(_:target:argument:)
url: https://developer.apple.com/documentation/foundation/runloop/cancelperform(_:target:argument:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cancelPerform(_:target:argument:)

*Instance Method*

Cancels the sending of a previously scheduled message.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cancelPerform(_ aSelector: Selector, target: Any, argument arg: Any?)
```

## Parameters

- `aSelector`: The previously-specified selector.
- `target`: The previously-specified target.
- `arg`: The previously-specified argument.

## Discussion

You can use this method to cancel a message previously scheduled using the [`perform(_:target:argument:order:modes:)`](perform(__target_argument_order_modes_)~2af6ac.md) method. The parameters identify the message you want to cancel and must match those originally specified when the selector was scheduled. This method removes the perform request from all modes of the run loop.

## See Also

### Scheduling and Canceling Tasks

- [`perform(_:)`](perform(__)~91d546.md) — Schedules a block that the run loop invokes.
- [`perform(inModes:block:)`](perform(inmodes_block_)~22e863.md) — Schedules a block that the run loop invokes when it’s running in any of the specified modes.
- [`perform(_:target:argument:order:modes:)`](perform(__target_argument_order_modes_)~2af6ac.md) — Schedules the sending of a message on the receiver.
- [`cancelPerformSelectors(withTarget:)`](cancelperformselectors(withtarget_)~3b4003.md) — Cancels all outstanding ordered performs scheduled with a given target.
