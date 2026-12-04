---
title: "perform(inModes:block:)"
path: /documentation/foundation/runloop/perform(inmodes:block:)
url: https://developer.apple.com/documentation/foundation/runloop/perform(inmodes:block:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# perform(inModes:block:)

*Instance Method*

Schedules a block that the run loop invokes when it’s running in any of the specified modes.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func perform(inModes modes: [RunLoop.Mode], block: @escaping @Sendable () -> Void)
```

## Parameters

- `modes`: An array of modes in which the run loop invokes the block.
- `block`: The block that the run loop invokes.

## See Also

### Scheduling and Canceling Tasks

- [`perform(_:)`](perform(__)~91d546.md) — Schedules a block that the run loop invokes.
- [`perform(_:target:argument:order:modes:)`](perform(__target_argument_order_modes_)~2af6ac.md) — Schedules the sending of a message on the receiver.
- [`cancelPerform(_:target:argument:)`](cancelperform(__target_argument_)~5703a5.md) — Cancels the sending of a previously scheduled message.
- [`cancelPerformSelectors(withTarget:)`](cancelperformselectors(withtarget_)~3b4003.md) — Cancels all outstanding ordered performs scheduled with a given target.
