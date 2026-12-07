---
title: "subscript(_:)"
path: /documentation/coreaudio/unsafemutableaudiobufferlistpointer/subscript(_:)
url: https://developer.apple.com/documentation/coreaudio/unsafemutableaudiobufferlistpointer/subscript(_:)
kind: subscript
module: Core Audio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# subscript(_:)

*Instance Subscript*

Access an indexed `AudioBuffer` (`mBuffers[i]`).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
subscript(index: UnsafeMutableAudioBufferListPointer.Index) -> UnsafeMutableAudioBufferListPointer.Element { get nonmutating set }
```
