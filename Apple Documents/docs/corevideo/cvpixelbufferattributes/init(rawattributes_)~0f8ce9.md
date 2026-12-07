---
title: "init(rawAttributes:)"
path: /documentation/corevideo/cvpixelbufferattributes/init(rawattributes:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferattributes/init(rawattributes:)
kind: init
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(rawAttributes:)

*Initializer*

Create an instance using a freeform attribute dictionary

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(rawAttributes: [String : any Sendable])
```

## Discussion

This dictionary should only contain the pixel buffer attributes that [`CVPixelBufferCreate(_:_:_:_:_:_:)`](../cvpixelbuffercreate(____________)~556ebf.md) function accepts.
