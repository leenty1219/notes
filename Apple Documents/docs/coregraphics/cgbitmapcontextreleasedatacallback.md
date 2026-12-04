---
title: "CGBitmapContextReleaseDataCallback"
path: /documentation/coregraphics/cgbitmapcontextreleasedatacallback
url: https://developer.apple.com/documentation/coregraphics/cgbitmapcontextreleasedatacallback
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGBitmapContextReleaseDataCallback

*Type Alias*

A callback function used to release data associate with the bitmap context.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGBitmapContextReleaseDataCallback = (UnsafeMutableRawPointer?, UnsafeMutableRawPointer?) -> Void
```

## Discussion

The `releaseInfo` parameter contains the contextual data that you passed to the `CGContext/init(data:width:height:bitsPerComponent:bytesPerRow:space:bitmapInfo:releaseCallback:releaseInfo:)` function. The `data` parameter contains a pointer to the bitmap data for you to release.
