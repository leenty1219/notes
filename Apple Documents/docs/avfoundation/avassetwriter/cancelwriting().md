---
title: "cancelWriting()"
path: /documentation/avfoundation/avassetwriter/cancelwriting()
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/cancelwriting()
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# cancelWriting()

*Instance Method*

Cancels the creation of the output file.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
func cancelWriting()
```

## Discussion

If the asset writer is in [`AVAssetWriter.Status.failed`](status-swift.enum/failed.md) or [`AVAssetWriter.Status.completed`](status-swift.enum/completed.md) state, calling this method has no effect. Otherwise, invoking it blocks the calling thread until the asset writer finishes canceling the writing session.

If the asset writer created an output file during the writing process, calling this method deletes the file.

## See Also

### Managing writing sessions

- [`start()`](start().md) — Prepares the writer to write media data to its output file.
- [`startWriting()`](startwriting().md) — Tells the writer to start writing its output. *(deprecated)*
- [`startSession(atSourceTime:)`](startsession(atsourcetime_)~671ab2.md) — Starts an asset-writing session.
- [`endSession(atSourceTime:)`](endsession(atsourcetime_)~2987da.md) — Finishes an asset-writing session.
- [`finishWriting(completionHandler:)`](finishwriting(completionhandler_)~9ea5f1.md) — Marks all unfinished inputs as finished and completes the writing of the output file.
- [`finishWriting()`](finishwriting().md) — Completes the writing of the output file. *(deprecated)*
