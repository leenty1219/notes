---
title: "cancellationHandler"
path: /documentation/foundation/progress/cancellationhandler
url: https://developer.apple.com/documentation/foundation/progress/cancellationhandler
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cancellationHandler

*Instance Property*

The block to invoke when canceling progress.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var cancellationHandler: (@Sendable () -> Void)? { get set }
```

## Discussion

If the receiver is a suboperation of another progress object, the system invokes the [`cancellationHandler`](cancellationhandler.md) block when canceling the containing progress object.

### Special Considerations

You’re responsible for canceling any work for the progress object.

You can invoke the cancellation handler on any queue. If you must do work on a specific queue, dispatch to that queue from within the cancellation handler block.

## See Also

### Reporting Progress

- [`totalUnitCount`](totalunitcount.md) — The total number of tracked units of work for the current progress.
- [`completedUnitCount`](completedunitcount.md) — The number of completed units of work for the current job.
- [`localizedDescription`](localizeddescription.md) — A localized description of tracked progress for the receiver.
- [`localizedAdditionalDescription`](localizedadditionaldescription.md) — A more specific localized description of tracked progress for the receiver.
- [`isCancellable`](iscancellable.md) — A Boolean value that indicates whether the receiver is tracking work that you can cancel.
- [`isCancelled`](iscancelled.md) — A Boolean value that Indicates whether the receiver is tracking canceled work.
- [`isPausable`](ispausable.md) — A Boolean value that indicates whether the receiver is tracking work that you can pause.
- [`isPaused`](ispaused.md) — A Boolean value that indicates whether the receiver is tracking paused work.
- [`pausingHandler`](pausinghandler.md) — The block to invoke when pausing progress.
