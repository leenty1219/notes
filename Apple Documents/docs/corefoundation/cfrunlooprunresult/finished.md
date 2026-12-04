---
title: "CFRunLoopRunResult.finished"
path: /documentation/corefoundation/cfrunlooprunresult/finished
url: https://developer.apple.com/documentation/corefoundation/cfrunlooprunresult/finished
kind: case
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRunResult.finished

*Case*

The running run loop mode has no sources or timers to process.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case finished
```

## See Also

### Constants

- [`CFRunLoopRunResult.stopped`](stopped.md) — [`CFRunLoopStop(_:)`](../cfrunloopstop(__)~e31255.md) was called on the run loop.
- [`CFRunLoopRunResult.timedOut`](timedout.md) — The specified time interval for running the run loop has passed.
- [`CFRunLoopRunResult.handledSource`](handledsource.md) — A source has been processed. This value is returned only if the run loop was told to run only until a source was processed.
