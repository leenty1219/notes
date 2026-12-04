---
title: "requestedTime"
path: /documentation/avfoundation/avassetimagegenerator/images/element/requestedtime
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/images/element/requestedtime
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# requestedTime

*Instance Property*

A time in the video timeline at which you request an image.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var requestedTime: CMTime { get }
```

## See Also

### Accessing image data

- [`image`](image.md) — An image for a requested time.
- [`actualTime`](actualtime.md) — The actual time in the video timeline at which the image generator creates the image.
