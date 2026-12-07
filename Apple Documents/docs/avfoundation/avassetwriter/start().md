---
title: "start()"
path: /documentation/avfoundation/avassetwriter/start()
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/start()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# start()

*Instance Method*

Prepares the writer to write media data to its output file.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func start() throws
```

## Discussion

> **Throws**
>
> An error if reading fails to start.

## See Also

### Managing writing sessions

- [`startWriting()`](startwriting().md) — Tells the writer to start writing its output. *(deprecated)*
- [`startSession(atSourceTime:)`](startsession(atsourcetime_)~671ab2.md) — Starts an asset-writing session.
- [`endSession(atSourceTime:)`](endsession(atsourcetime_)~2987da.md) — Finishes an asset-writing session.
- [`finishWriting(completionHandler:)`](finishwriting(completionhandler_)~9ea5f1.md) — Marks all unfinished inputs as finished and completes the writing of the output file.
- [`cancelWriting()`](cancelwriting().md) — Cancels the creation of the output file.
- [`finishWriting()`](finishwriting().md) — Completes the writing of the output file. *(deprecated)*
