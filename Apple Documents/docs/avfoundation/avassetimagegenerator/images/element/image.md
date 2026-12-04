---
title: "image"
path: /documentation/avfoundation/avassetimagegenerator/images/element/image
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/images/element/image
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# image

*Instance Property*

An image for a requested time.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var image: CGImage { get throws }
```

## See Also

### Accessing image data

- [`requestedTime`](requestedtime.md) — A time in the video timeline at which you request an image.
- [`actualTime`](actualtime.md) — The actual time in the video timeline at which the image generator creates the image.
