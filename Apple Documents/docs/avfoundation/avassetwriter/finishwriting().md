---
title: "finishWriting()"
path: /documentation/avfoundation/avassetwriter/finishwriting()
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/finishwriting()
kind: method
module: AVFoundation
platforms: "tvOS 9.0+ (deprecated 9.0)"
---

# finishWriting()

*Instance Method*

Completes the writing of the output file.

**Availability:** tvOS 9.0+ (deprecated 9.0)

```swift
func finishWriting() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if writing can be finished, otherwise [`false`](../../swift/false.md).

## See Also

### Managing writing sessions

- [`start()`](start().md) — Prepares the writer to write media data to its output file.
- [`startWriting()`](startwriting().md) — Tells the writer to start writing its output. *(deprecated)*
- [`startSession(atSourceTime:)`](startsession(atsourcetime_)~671ab2.md) — Starts an asset-writing session.
- [`endSession(atSourceTime:)`](endsession(atsourcetime_)~2987da.md) — Finishes an asset-writing session.
- [`finishWriting(completionHandler:)`](finishwriting(completionhandler_)~9ea5f1.md) — Marks all unfinished inputs as finished and completes the writing of the output file.
- [`cancelWriting()`](cancelwriting().md) — Cancels the creation of the output file.
