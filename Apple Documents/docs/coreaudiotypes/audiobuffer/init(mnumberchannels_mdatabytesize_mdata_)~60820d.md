---
title: "init(mNumberChannels:mDataByteSize:mData:)"
path: /documentation/coreaudiotypes/audiobuffer/init(mnumberchannels:mdatabytesize:mdata:)
url: https://developer.apple.com/documentation/coreaudiotypes/audiobuffer/init(mnumberchannels:mdatabytesize:mdata:)
kind: init
module: Core Audio Types
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(mNumberChannels:mDataByteSize:mData:)

*Initializer*

Creates an audio buffer with audio data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(mNumberChannels: UInt32, mDataByteSize: UInt32, mData: UnsafeMutableRawPointer?)
```

## Parameters

- `mNumberChannels`: The number of interleaved channels in the buffer.
- `mDataByteSize`: The number of bytes in the buffer.
- `mData`: A pointer to a buffer of audio data.

## See Also

### Creating a Buffer

- [`init()`](init().md) — Creates an empty audio buffer.
