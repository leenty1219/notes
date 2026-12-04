---
title: "init(tags:pixelBuffer:)"
path: /documentation/coremedia/cmtaggedbuffer/init(tags:pixelbuffer:)
url: https://developer.apple.com/documentation/coremedia/cmtaggedbuffer/init(tags:pixelbuffer:)
kind: init
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(tags:pixelBuffer:)

*Initializer*

Creates a new tagged buffer from tags and an existing pixel buffer.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(tags: [CMTag], pixelBuffer: CVPixelBuffer)
```

## Parameters

- `tags`: The tags to assign to the buffer.
- `pixelBuffer`: A pixel buffer containing image-based media to associate with the tags.

## See Also

### Creating Tagged Buffers

- [`init(tags:buffer:)`](init(tags_buffer_)~d6232d.md) — Creates a new tagged buffer from tags and an existing media buffer.
- [`init(tags:sampleBuffer:)`](init(tags_samplebuffer_)~a20316.md) — Creates a new tagged buffer from tags and an existing sample buffer.
