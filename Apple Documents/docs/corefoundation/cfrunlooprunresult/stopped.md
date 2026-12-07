---
title: "CFRunLoopRunResult.stopped"
path: /documentation/corefoundation/cfrunlooprunresult/stopped
url: https://developer.apple.com/documentation/corefoundation/cfrunlooprunresult/stopped
kind: case
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRunResult.stopped

*Case*

[`CFRunLoopStop(_:)`](../cfrunloopstop(__)~e31255.md) was called on the run loop.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case stopped
```

## See Also

### Constants

- [`CFRunLoopRunResult.finished`](finished.md) — The running run loop mode has no sources or timers to process.
- [`CFRunLoopRunResult.timedOut`](timedout.md) — The specified time interval for running the run loop has passed.
- [`CFRunLoopRunResult.handledSource`](handledsource.md) — A source has been processed. This value is returned only if the run loop was told to run only until a source was processed.
