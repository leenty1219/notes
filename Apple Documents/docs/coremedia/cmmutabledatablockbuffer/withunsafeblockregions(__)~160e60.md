---
title: "withUnsafeBlockRegions(_:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/withunsafeblockregions(_:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/withunsafeblockregions(_:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withUnsafeBlockRegions(_:)

*Instance Method*

Access the potentially non-contiguous memory region referenced by this block buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func withUnsafeBlockRegions<R>(_ body: ([CMReadOnlyDataBlockBuffer.BlockRegion]) throws -> sending R) rethrows -> sending R
```
