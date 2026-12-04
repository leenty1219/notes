---
title: "customVideoCompositorClass"
path: /documentation/avfoundation/avmutablevideocomposition/customvideocompositorclass
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/customvideocompositorclass
kind: property
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 26.0), iPadOS 7.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# customVideoCompositorClass

*Instance Property*

The custom compositor class to use.

**Availability:** iOS 7.0+ (deprecated 26.0), iPadOS 7.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
var customVideoCompositorClass: (any AVVideoCompositing.Type)? { get set }
```

## Discussion

The default value is `nil`, indicating that the internal video compositor is used
