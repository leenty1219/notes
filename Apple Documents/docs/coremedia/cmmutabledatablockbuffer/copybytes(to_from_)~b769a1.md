---
title: "copyBytes(to:from:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/copybytes(to:from:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/copybytes(to:from:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# copyBytes(to:from:)

*Instance Method*

Copy the bytes from the given range to the destination buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func copyBytes<R>(to destination: UnsafeMutableRawBufferPointer, from range: R) where R : RangeExpression, R.Bound == Int
```
