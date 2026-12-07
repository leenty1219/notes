---
title: "init(mNumberBuffers:mBuffers:)"
path: /documentation/coreaudiotypes/audiobufferlist/init(mnumberbuffers:mbuffers:)
url: https://developer.apple.com/documentation/coreaudiotypes/audiobufferlist/init(mnumberbuffers:mbuffers:)
kind: init
module: Core Audio Types
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(mNumberBuffers:mBuffers:)

*Initializer*

Creates an audio buffer list with audio buffers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(mNumberBuffers: UInt32, mBuffers: AudioBuffer)
```

## Parameters

- `mNumberBuffers`: The number of audio buffers in the list.
- `mBuffers`: A variable-length array of audio buffers.

## See Also

### Creating a Buffer List

- [`init()`](init().md) — Creates an empty audio buffer list.
