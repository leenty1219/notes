---
title: "isCancelled"
path: /documentation/foundation/progress/iscancelled
url: https://developer.apple.com/documentation/foundation/progress/iscancelled
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isCancelled

*Instance Property*

A Boolean value that Indicates whether the receiver is tracking canceled work.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isCancelled: Bool { get }
```

## Discussion

By default, [`Progress`](../progress.md) is KVO-compliant for this property. It sends notifications on the same thread that updates the property.

If the receiver has a canceled containing progress object, the receiver reports a canceled status.

## See Also

### Related Documentation

- [`cancel()`](cancel().md) — Cancels progress tracking.

### Reporting Progress

- [`totalUnitCount`](totalunitcount.md) — The total number of tracked units of work for the current progress.
- [`completedUnitCount`](completedunitcount.md) — The number of completed units of work for the current job.
- [`localizedDescription`](localizeddescription.md) — A localized description of tracked progress for the receiver.
- [`localizedAdditionalDescription`](localizedadditionaldescription.md) — A more specific localized description of tracked progress for the receiver.
- [`isCancellable`](iscancellable.md) — A Boolean value that indicates whether the receiver is tracking work that you can cancel.
- [`cancellationHandler`](cancellationhandler.md) — The block to invoke when canceling progress.
- [`isPausable`](ispausable.md) — A Boolean value that indicates whether the receiver is tracking work that you can pause.
- [`isPaused`](ispaused.md) — A Boolean value that indicates whether the receiver is tracking paused work.
- [`pausingHandler`](pausinghandler.md) — The block to invoke when pausing progress.
