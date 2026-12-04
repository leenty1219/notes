---
title: "init(tags:sampleBuffer:)"
path: /documentation/coremedia/cmtaggedbuffer/init(tags:samplebuffer:)
url: https://developer.apple.com/documentation/coremedia/cmtaggedbuffer/init(tags:samplebuffer:)
kind: init
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(tags:sampleBuffer:)

*Initializer*

Creates a new tagged buffer from tags and an existing sample buffer.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(tags: [CMTag], sampleBuffer: CMSampleBuffer)
```

## Parameters

- `tags`: The tags to assign to the buffer.
- `sampleBuffer`: A sample buffer to associate with the tags.

## See Also

### Creating Tagged Buffers

- [`init(tags:buffer:)`](init(tags_buffer_)~d6232d.md) — Creates a new tagged buffer from tags and an existing media buffer.
- [`init(tags:pixelBuffer:)`](init(tags_pixelbuffer_)~2831b7.md) — Creates a new tagged buffer from tags and an existing pixel buffer.
