---
title: "replaceAll(with:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/replaceall(with:)-4sg07
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/replaceall(with:)-4sg07
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# replaceAll(with:)

*Instance Method*

Replace all data in the buffer with new bytes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func replaceAll(with bytes: UnsafeRawBufferPointer)
```

## Parameters

- `bytes`: The replacement data. This must have the same `count` as the block buffer.
