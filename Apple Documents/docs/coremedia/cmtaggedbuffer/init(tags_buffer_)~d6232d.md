---
title: "init(tags:buffer:)"
path: /documentation/coremedia/cmtaggedbuffer/init(tags:buffer:)
url: https://developer.apple.com/documentation/coremedia/cmtaggedbuffer/init(tags:buffer:)
kind: init
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(tags:buffer:)

*Initializer*

Creates a new tagged buffer from tags and an existing media buffer.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(tags: [CMTag], buffer: CMTaggedBuffer.Buffer)
```

## Parameters

- `tags`: The tags to assign to the buffer.
- `buffer`: The buffer, wrapped as a [`CMTaggedBuffer.Buffer`](buffer-swift.enum.md), to associate with the tags.

## See Also

### Creating Tagged Buffers

- [`init(tags:sampleBuffer:)`](init(tags_samplebuffer_)~a20316.md) — Creates a new tagged buffer from tags and an existing sample buffer.
- [`init(tags:pixelBuffer:)`](init(tags_pixelbuffer_)~2831b7.md) — Creates a new tagged buffer from tags and an existing pixel buffer.
