---
title: "sizeInBytes(maximumBuffers:)"
path: /documentation/coreaudiotypes/audiobufferlist/sizeinbytes(maximumbuffers:)
url: https://developer.apple.com/documentation/coreaudiotypes/audiobufferlist/sizeinbytes(maximumbuffers:)
kind: method
module: Core Audio Types
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# sizeInBytes(maximumBuffers:)

*Type Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func sizeInBytes(maximumBuffers: Int) -> Int
```

## Return Value

The size in bytes of an `AudioBufferList` that can hold up to `maximumBuffers` `AudioBuffer`s.
