---
title: "init(subBlockCapacity:blockSource:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/init(subblockcapacity:blocksource:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/init(subblockcapacity:blocksource:)
kind: init
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(subBlockCapacity:blockSource:)

*Initializer*

Creates a block buffer with at least `subBlockCapacity` number of sub blocks.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(subBlockCapacity: Int, blockSource: CMMutableDataBlockBuffer.BlockSource? = nil)
```

## Parameters

- `subBlockCapacity`: Number of sub-blocks the new block buffer shall accommodate before expansion occurs. A value of zero means “do the reasonable default”.
- `blockSource`: Optional source to allocate and deallocate memory for the data blocks.
