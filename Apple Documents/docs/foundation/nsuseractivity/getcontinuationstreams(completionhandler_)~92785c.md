---
title: "getContinuationStreams(completionHandler:)"
path: /documentation/foundation/nsuseractivity/getcontinuationstreams(completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsuseractivity/getcontinuationstreams(completionhandler:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getContinuationStreams(completionHandler:)

*Instance Method*

Requests streams back to the originating app.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getContinuationStreams(completionHandler: @escaping @Sendable (InputStream?, OutputStream?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func continuationStreams() async throws -> (InputStream, OutputStream)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: The completion handler block that returns streams.

  The block takes three arguments:

  - **`inputStream`**: The stream from which the continuing app can read data written by the originating app.
- **`outputStream`**: The stream to which the continuing app writes data to be read by the originating app.
- **`error`**: If successful, `nil`; if not successful, an [`NSError`](../nserror.md) object that encapsulates the reason why the streams could not be created.

## Discussion

When an app is launched for a continuation event, it can request streams back to the originating app. Streams can be successfully retrieved only from the [`NSUserActivity`](../nsuseractivity.md) object in the [`NSApplication`](../../appkit/nsapplication.md) or [`UIApplication`](../../uikit/uiapplication.md) delegate that is called for a continuation event. The streams are provided by the completion handler in an unopened state, and the delegate should open them immediately to start communicating with the continuing side.

Continuation streams are an optional feature of Handoff, and most user activities do not need them for successful continuation. When streams are needed, a simple request from the continuing app accompanied by a response from the originating app is enough for most continuation events.

## See Also

### Working with continuation streams

- [`supportsContinuationStreams`](supportscontinuationstreams.md) — A Boolean value that determines whether the continuing app can request streams to be opened back to the originating app.
