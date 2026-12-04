---
title: "init(copying:blockSource:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/init(copying:blocksource:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/init(copying:blocksource:)
kind: init
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(copying:blockSource:)

*Initializer*

Creates a block buffer by copying the given audio buffer list.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(copying audioBuffers: UnsafePointer<AudioBufferList>, blockSource: CMMutableDataBlockBuffer.BlockSource? = nil)
```

## Parameters

- `audioBuffers`: Audio buffer list to copy into the new block buffer.
- `blockSource`: Optional source to allocate and deallocate memory for the data blocks.
