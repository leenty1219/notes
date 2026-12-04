---
title: "flush(removingDisplayedImage:completionHandler:)"
path: /documentation/avfoundation/avsamplebuffervideorenderer/flush(removingdisplayedimage:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/flush(removingdisplayedimage:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# flush(removingDisplayedImage:completionHandler:)

*Instance Method*

Tells the video renderer to discard pending enqueued sample buffers.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func flush(removingDisplayedImage removeDisplayedImage: Bool, completionHandler handler: (@Sendable () -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
func flush(removingDisplayedImage removeDisplayedImage: Bool) async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `removeDisplayedImage`: A Boolean value that indicates whether to remove the display image.
- `handler`: A completion handler the system invokes when the flush completes.

## See Also

### Flushing the renderer

- [`requiresFlushToResumeDecoding`](requiresflushtoresumedecoding.md) — A Boolean value that Indicates whether the renderer requires flushing to continue decoding frames. *(deprecated)*
- [`requiresFlushToResumeDecodingDidChangeNotification`](requiresflushtoresumedecodingdidchangenotification.md) — A notification that indicates that the video renderer requires flushing to continue rendering sample buffers. *(deprecated)*
- [`AVSampleBufferVideoRendererRequiresFlushToResumeDecodingDidChangeNotificationRequiresFlushKey`](../avsamplebuffervideorendererrequiresflushtoresumedecodingdidchangenotificationrequiresflushkey.md) *(deprecated)*
