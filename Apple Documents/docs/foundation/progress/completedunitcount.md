---
title: "completedUnitCount"
path: /documentation/foundation/progress/completedunitcount
url: https://developer.apple.com/documentation/foundation/progress/completedunitcount
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# completedUnitCount

*Instance Property*

The number of completed units of work for the current job.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var completedUnitCount: Int64 { get set }
```

## Discussion

For an [`Progress`](../progress.md) with a kind of [`file`](../progresskind/file.md), the unit of this property is bytes, and the [`fileTotalCountKey`](../progressuserinfokey/filetotalcountkey.md) and [`fileCompletedCountKey`](../progressuserinfokey/filecompletedcountkey.md) keys in the `userInfo` dictionary report the overall count of files.

For any other kind of [`Progress`](../progress.md), the unit of measurement doesn’t matter as long as it’s consistent. You can report the values to the user in the [`localizedDescription`](localizeddescription.md) and [`localizedAdditionalDescription`](localizedadditionaldescription.md).

## See Also

### Related Documentation

- [`fractionCompleted`](fractioncompleted.md) — The fraction of the overall work that the progress object completes, including work from its suboperations.

### Reporting Progress

- [`totalUnitCount`](totalunitcount.md) — The total number of tracked units of work for the current progress.
- [`localizedDescription`](localizeddescription.md) — A localized description of tracked progress for the receiver.
- [`localizedAdditionalDescription`](localizedadditionaldescription.md) — A more specific localized description of tracked progress for the receiver.
- [`isCancellable`](iscancellable.md) — A Boolean value that indicates whether the receiver is tracking work that you can cancel.
- [`isCancelled`](iscancelled.md) — A Boolean value that Indicates whether the receiver is tracking canceled work.
- [`cancellationHandler`](cancellationhandler.md) — The block to invoke when canceling progress.
- [`isPausable`](ispausable.md) — A Boolean value that indicates whether the receiver is tracking work that you can pause.
- [`isPaused`](ispaused.md) — A Boolean value that indicates whether the receiver is tracking paused work.
- [`pausingHandler`](pausinghandler.md) — The block to invoke when pausing progress.
