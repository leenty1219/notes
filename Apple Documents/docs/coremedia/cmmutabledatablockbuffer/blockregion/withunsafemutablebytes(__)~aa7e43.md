---
title: "withUnsafeMutableBytes(_:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/blockregion/withunsafemutablebytes(_:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/blockregion/withunsafemutablebytes(_:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withUnsafeMutableBytes(_:)

*Instance Method*

Calls the given closure with a mutable pointer to the underlying bytes of the region’s contiguous storage.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func withUnsafeMutableBytes<ResultType>(_ body: (UnsafeMutableRawBufferPointer) throws -> ResultType) rethrows -> ResultType
```
