---
title: "makeBlockBuffer(copying:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/memorypool/makeblockbuffer(copying:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/memorypool/makeblockbuffer(copying:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# makeBlockBuffer(copying:)

*Instance Method*

Creates a block buffer by copying the given audio buffer list.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final func makeBlockBuffer(copying audioBuffers: UnsafePointer<AudioBufferList>) -> CMMutableDataBlockBuffer
```
