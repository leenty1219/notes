---
title: "withUnsafeMutableBlockRegions(_:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/withunsafemutableblockregions(_:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/withunsafemutableblockregions(_:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withUnsafeMutableBlockRegions(_:)

*Instance Method*

Access the potentially non-contiguous memory region referenced by this block buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func withUnsafeMutableBlockRegions<R>(_ body: ([CMMutableDataBlockBuffer.BlockRegion]) throws -> sending R) rethrows -> sending R
```
