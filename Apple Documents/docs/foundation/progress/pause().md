---
title: "pause()"
path: /documentation/foundation/progress/pause()
url: https://developer.apple.com/documentation/foundation/progress/pause()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# pause()

*Instance Method*

Pauses progress tracking.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func pause()
```

## Discussion

This method invokes the block for [`pausingHandler`](pausinghandler.md), if there is one, and ensures that any subsequent reads of the [`isPaused`](ispaused.md) property return [`true`](../../swift/true.md).

If the receiver has suboperations, the system pauses their progress as well.

## See Also

### Controlling Progress

- [`cancel()`](cancel().md) — Cancels progress tracking.
- [`resume()`](resume().md) — Resumes progress tracking.
- [`resumingHandler`](resuminghandler.md) — The block to invoke when progress resumes.
