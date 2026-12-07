---
title: "startSession(atSourceTime:)"
path: /documentation/avfoundation/avassetwriter/startsession(atsourcetime:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/startsession(atsourcetime:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# startSession(atSourceTime:)

*Instance Method*

Starts an asset-writing session.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
func startSession(atSourceTime startTime: CMTime)
```

## Parameters

- `startTime`: The starting asset time for the sample-writing session, in the timeline of the source samples.

## Discussion

You must call this method after you call [`startWriting()`](startwriting().md), but before you append sample data to asset writer inputs.

Each writing session has a start time that, where allowed by the file format you’re writing, defines the mapping from the timeline of source samples to the timeline of the written file. In the case of the QuickTime movie file format, the first session begins at movie time `0`, so a sample you append with timestamp `T` plays at movie time (`T-startTime`). The writer adds samples with timestamps earlier than the start time to the output file, but they don’t display during playback. If the earliest sample for an input has a timestamp later than the start time, the system inserts an empty edit to preserve synchronization between tracks of the output asset.

To end a session, call [`endSession(atSourceTime:)`](endsession(atsourcetime_)~2987da.md)or [`finishWriting(completionHandler:)`](finishwriting(completionhandler_)~9ea5f1.md)

> **Note**
>
>  An asset writer doesn’t support multiple sample-writing sessions. It’s an error to call [`startSession(atSourceTime:)`](startsession(atsourcetime_)~671ab2.md) a second time after calling [`endSession(atSourceTime:)`](endsession(atsourcetime_)~2987da.md).

## See Also

### Managing writing sessions

- [`start()`](start().md) — Prepares the writer to write media data to its output file.
- [`startWriting()`](startwriting().md) — Tells the writer to start writing its output. *(deprecated)*
- [`endSession(atSourceTime:)`](endsession(atsourcetime_)~2987da.md) — Finishes an asset-writing session.
- [`finishWriting(completionHandler:)`](finishwriting(completionhandler_)~9ea5f1.md) — Marks all unfinished inputs as finished and completes the writing of the output file.
- [`cancelWriting()`](cancelwriting().md) — Cancels the creation of the output file.
- [`finishWriting()`](finishwriting().md) — Completes the writing of the output file. *(deprecated)*
