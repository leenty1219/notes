---
title: "mNumberChannels"
path: /documentation/coreaudiotypes/audiobuffer/mnumberchannels
url: https://developer.apple.com/documentation/coreaudiotypes/audiobuffer/mnumberchannels
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mNumberChannels

*Instance Property*

The number of interleaved channels in the buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mNumberChannels: UInt32
```

## Discussion

A value of `1` indicates the buffer is noninterleaved.

## See Also

### Accessing the Audio

- [`mDataByteSize`](mdatabytesize.md) — The number of bytes in the buffer.
- [`mData`](mdata.md) — A pointer to a buffer of audio data.
