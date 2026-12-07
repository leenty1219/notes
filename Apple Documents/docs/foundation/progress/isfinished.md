---
title: "isFinished"
path: /documentation/foundation/progress/isfinished
url: https://developer.apple.com/documentation/foundation/progress/isfinished
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isFinished

*Instance Property*

A Boolean value that indicates the progress object is complete.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isFinished: Bool { get }
```

## Discussion

A progress object finishes when the [`completedUnitCount`](completedunitcount.md) equals or exceeds the [`totalUnitCount`](totalunitcount.md).

By default, [`Progress`](../progress.md) is KVO-compliant for this property. It sends notifications on the same thread that updates the property.

## See Also

### Observing Progress

- [`isIndeterminate`](isindeterminate.md) — A Boolean value that indicates whether the tracked progress is indeterminate.
- [`fractionCompleted`](fractioncompleted.md) — The fraction of the overall work that the progress object completes, including work from its suboperations.
