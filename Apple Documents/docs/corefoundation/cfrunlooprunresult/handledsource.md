---
title: "CFRunLoopRunResult.handledSource"
path: /documentation/corefoundation/cfrunlooprunresult/handledsource
url: https://developer.apple.com/documentation/corefoundation/cfrunlooprunresult/handledsource
kind: case
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRunResult.handledSource

*Case*

A source has been processed. This value is returned only if the run loop was told to run only until a source was processed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case handledSource
```

## See Also

### Constants

- [`CFRunLoopRunResult.finished`](finished.md) — The running run loop mode has no sources or timers to process.
- [`CFRunLoopRunResult.stopped`](stopped.md) — [`CFRunLoopStop(_:)`](../cfrunloopstop(__)~e31255.md) was called on the run loop.
- [`CFRunLoopRunResult.timedOut`](timedout.md) — The specified time interval for running the run loop has passed.
