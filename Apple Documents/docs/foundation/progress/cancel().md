---
title: "cancel()"
path: /documentation/foundation/progress/cancel()
url: https://developer.apple.com/documentation/foundation/progress/cancel()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cancel()

*Instance Method*

Cancels progress tracking.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cancel()
```

## Discussion

This method invokes the block for [`cancellationHandler`](cancellationhandler.md), if there is one, and ensures that any subsequent reads of the [`isCancelled`](iscancelled.md) property return [`true`](../../swift/true.md).

If the receiver has suboperations, the system cancels their progress as well.

## See Also

### Controlling Progress

- [`pause()`](pause().md) — Pauses progress tracking.
- [`resume()`](resume().md) — Resumes progress tracking.
- [`resumingHandler`](resuminghandler.md) — The block to invoke when progress resumes.
