---
title: "isPausable"
path: /documentation/foundation/progress/ispausable
url: https://developer.apple.com/documentation/foundation/progress/ispausable
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isPausable

*Instance Property*

A Boolean value that indicates whether the receiver is tracking work that you can pause.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isPausable: Bool { get set }
```

## Discussion

By default, [`Progress`](../progress.md) objects aren’t pausable.

You typically use this property to communicate whether controls for pausing appear in a progress-reporting user interface. [`Progress`](../progress.md) itself doesn’t do anything with this property other than help pass the value from progress reporters to progress observers.

If an `NSProgress` is pausable, implement the ability to pause either by setting a block for the [`pausingHandler`](pausinghandler.md) property, or by polling the [`isPaused`](ispaused.md) property periodically while performing the relevant work.

It’s valid for the value of this property to change during the lifetime of an `NSProgress` object. By default, `NSProgress` is KVO-compliant for this property. It sends notifications on the same thread that updates the property.

## See Also

### Reporting Progress

- [`totalUnitCount`](totalunitcount.md) — The total number of tracked units of work for the current progress.
- [`completedUnitCount`](completedunitcount.md) — The number of completed units of work for the current job.
- [`localizedDescription`](localizeddescription.md) — A localized description of tracked progress for the receiver.
- [`localizedAdditionalDescription`](localizedadditionaldescription.md) — A more specific localized description of tracked progress for the receiver.
- [`isCancellable`](iscancellable.md) — A Boolean value that indicates whether the receiver is tracking work that you can cancel.
- [`isCancelled`](iscancelled.md) — A Boolean value that Indicates whether the receiver is tracking canceled work.
- [`cancellationHandler`](cancellationhandler.md) — The block to invoke when canceling progress.
- [`isPaused`](ispaused.md) — A Boolean value that indicates whether the receiver is tracking paused work.
- [`pausingHandler`](pausinghandler.md) — The block to invoke when pausing progress.
