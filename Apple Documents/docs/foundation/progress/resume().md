---
title: "resume()"
path: /documentation/foundation/progress/resume()
url: https://developer.apple.com/documentation/foundation/progress/resume()
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resume()

*Instance Method*

Resumes progress tracking.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func resume()
```

## Discussion

This method invokes the block for [`resumingHandler`](resuminghandler.md), if there is one, and ensures that any subsequent reads of the [`isPaused`](ispaused.md) property return [`false`](../../swift/false.md).

If the receiver has suboperations, the system resumes their progress as well.

## See Also

### Controlling Progress

- [`cancel()`](cancel().md) — Cancels progress tracking.
- [`pause()`](pause().md) — Pauses progress tracking.
- [`resumingHandler`](resuminghandler.md) — The block to invoke when progress resumes.
