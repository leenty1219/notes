---
title: "requiresFlushToResumeDecoding"
path: /documentation/avfoundation/avsamplebuffervideorenderer/requiresflushtoresumedecoding
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/requiresflushtoresumedecoding
kind: property
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# requiresFlushToResumeDecoding

*Instance Property*

A Boolean value that Indicates whether the renderer requires flushing to continue decoding frames.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var requiresFlushToResumeDecoding: Bool { get }
```

## Discussion

When your app enters a state where using a video decoder resources is not permissible, the value of this property changes to [`true`](../../swift/true.md) along with the video renderer’s status changing to [`AVQueuedSampleBufferRenderingStatus.failed`](../avqueuedsamplebufferrenderingstatus/failed.md). To resume rendering sample buffers, you must first reset the video renderer by calling [`flush()`](../avqueuedsamplebufferrendering/flush().md) or [`flush(removingDisplayedImage:completionHandler:)`](flush(removingdisplayedimage_completionhandler_)~a5a6ab.md).

This property is not key-value observable. Instead, track changes to this property by observing notifications of type [`requiresFlushToResumeDecodingDidChangeNotification`](requiresflushtoresumedecodingdidchangenotification.md).

## See Also

### Flushing the renderer

- [`requiresFlushToResumeDecodingDidChangeNotification`](requiresflushtoresumedecodingdidchangenotification.md) — A notification that indicates that the video renderer requires flushing to continue rendering sample buffers. *(deprecated)*
- [`AVSampleBufferVideoRendererRequiresFlushToResumeDecodingDidChangeNotificationRequiresFlushKey`](../avsamplebuffervideorendererrequiresflushtoresumedecodingdidchangenotificationrequiresflushkey.md) *(deprecated)*
- [`flush(removingDisplayedImage:completionHandler:)`](flush(removingdisplayedimage_completionhandler_)~a5a6ab.md) — Tells the video renderer to discard pending enqueued sample buffers. *(deprecated)*
