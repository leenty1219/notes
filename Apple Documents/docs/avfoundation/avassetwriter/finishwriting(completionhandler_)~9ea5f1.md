---
title: "finishWriting(completionHandler:)"
path: /documentation/avfoundation/avassetwriter/finishwriting(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/finishwriting(completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# finishWriting(completionHandler:)

*Instance Method*

Marks all unfinished inputs as finished and completes the writing of the output file.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func finishWriting(completionHandler handler: @escaping @Sendable () -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
func finishWriting() async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `handler`: A completion handler the system invokes when it finishes writing. Determine the success or failure of the writing session by querying the asset writer’s [`status`](status-swift.property.md) property value.

## Discussion

To ensure the asset writer finishes writing all samples, call this method only after all calls to [`append(_:)`](../avassetwriterinput/append(__)~1fd0af.md) or [`append(_:withPresentationTime:)`](../avassetwriterinputpixelbufferadaptor/append(__withpresentationtime_)~fe6132.md) return.

## See Also

### Managing writing sessions

- [`start()`](start().md) — Prepares the writer to write media data to its output file.
- [`startWriting()`](startwriting().md) — Tells the writer to start writing its output. *(deprecated)*
- [`startSession(atSourceTime:)`](startsession(atsourcetime_)~671ab2.md) — Starts an asset-writing session.
- [`endSession(atSourceTime:)`](endsession(atsourcetime_)~2987da.md) — Finishes an asset-writing session.
- [`cancelWriting()`](cancelwriting().md) — Cancels the creation of the output file.
- [`finishWriting()`](finishwriting().md) — Completes the writing of the output file. *(deprecated)*
