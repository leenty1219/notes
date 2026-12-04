---
title: "didFailToDecodeNotification"
path: /documentation/avfoundation/avsamplebuffervideorenderer/didfailtodecodenotification
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/didfailtodecodenotification
kind: property
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# didFailToDecodeNotification

*Type Property*

A notification that indicates the video renderer fails to decode a sample buffer.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
class let didFailToDecodeNotification: NSNotification.Name
```

## See Also

### Handling decode failures

- [`didFailToDecodeNotificationErrorKey`](didfailtodecodenotificationerrorkey.md) — A key to retrieve an error object that provides the details of the failure. *(deprecated)*
