---
title: "CFRunLoopRunResult.timedOut"
path: /documentation/corefoundation/cfrunlooprunresult/timedout
url: https://developer.apple.com/documentation/corefoundation/cfrunlooprunresult/timedout
kind: case
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRunResult.timedOut

*Case*

The specified time interval for running the run loop has passed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case timedOut
```

## See Also

### Constants

- [`CFRunLoopRunResult.finished`](finished.md) — The running run loop mode has no sources or timers to process.
- [`CFRunLoopRunResult.stopped`](stopped.md) — [`CFRunLoopStop(_:)`](../cfrunloopstop(__)~e31255.md) was called on the run loop.
- [`CFRunLoopRunResult.handledSource`](handledsource.md) — A source has been processed. This value is returned only if the run loop was told to run only until a source was processed.
