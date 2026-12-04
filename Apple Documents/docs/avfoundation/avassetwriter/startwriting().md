---
title: "startWriting()"
path: /documentation/avfoundation/avassetwriter/startwriting()
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/startwriting()
kind: method
module: AVFoundation
platforms: "iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# startWriting()

*Instance Method*

Tells the writer to start writing its output.

**Availability:** iOS 4.1+ (deprecated 27.0), iPadOS 4.1+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func startWriting() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if writing starts successfully; otherwise [`false`](../../swift/false.md).

## Discussion

You must call this method after you configure the writer and add its inputs to prepare the object to write data. After you call this method, your app can start writing sessions by calling [`startSession(atSourceTime:)`](startsession(atsourcetime_)~671ab2.md) and can write media samples using the methods that the asset writer’s inputs provide.

If writing fails to start, this method returns [`false`](../../swift/false.md). In this case, check the values of the [`status`](status-swift.property.md) and [`error`](error.md) properties to determine the reason for the failure.

## See Also

### Managing writing sessions

- [`start()`](start().md) — Prepares the writer to write media data to its output file.
- [`startSession(atSourceTime:)`](startsession(atsourcetime_)~671ab2.md) — Starts an asset-writing session.
- [`endSession(atSourceTime:)`](endsession(atsourcetime_)~2987da.md) — Finishes an asset-writing session.
- [`finishWriting(completionHandler:)`](finishwriting(completionhandler_)~9ea5f1.md) — Marks all unfinished inputs as finished and completes the writing of the output file.
- [`cancelWriting()`](cancelwriting().md) — Cancels the creation of the output file.
- [`finishWriting()`](finishwriting().md) — Completes the writing of the output file. *(deprecated)*
