---
title: "requiresFlushToResumeDecodingDidChangeNotification"
path: /documentation/avfoundation/avsamplebuffervideorenderer/requiresflushtoresumedecodingdidchangenotification
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/requiresflushtoresumedecodingdidchangenotification
kind: property
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# requiresFlushToResumeDecodingDidChangeNotification

*Type Property*

A notification that indicates that the video renderer requires flushing to continue rendering sample buffers.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
class let requiresFlushToResumeDecodingDidChangeNotification: NSNotification.Name
```

## See Also

### Flushing the renderer

- [`requiresFlushToResumeDecoding`](requiresflushtoresumedecoding.md) — A Boolean value that Indicates whether the renderer requires flushing to continue decoding frames. *(deprecated)*
- [`AVSampleBufferVideoRendererRequiresFlushToResumeDecodingDidChangeNotificationRequiresFlushKey`](../avsamplebuffervideorendererrequiresflushtoresumedecodingdidchangenotificationrequiresflushkey.md) *(deprecated)*
- [`flush(removingDisplayedImage:completionHandler:)`](flush(removingdisplayedimage_completionhandler_)~a5a6ab.md) — Tells the video renderer to discard pending enqueued sample buffers. *(deprecated)*
