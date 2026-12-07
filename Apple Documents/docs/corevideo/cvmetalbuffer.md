---
title: "CVMetalBuffer"
path: /documentation/corevideo/cvmetalbuffer
url: https://developer.apple.com/documentation/corevideo/cvmetalbuffer
kind: typealias
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# CVMetalBuffer

*Type Alias*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
typealias CVMetalBuffer = CVBuffer
```

## Discussion

Metal buffer based CVPixelBuffer wrapped buffer

IMPORTANT NOTE: Clients should retain CVMetalBuffer objects until they are done using the contents in them. Retaining a CVMetalBuffer is your way to indicate that you’re still using the image in the buffer, and that it should not be recycled yet.
