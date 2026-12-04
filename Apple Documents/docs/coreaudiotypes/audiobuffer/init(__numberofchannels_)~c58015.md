---
title: "init(_:numberOfChannels:)"
path: /documentation/coreaudiotypes/audiobuffer/init(_:numberofchannels:)
url: https://developer.apple.com/documentation/coreaudiotypes/audiobuffer/init(_:numberofchannels:)
kind: init
module: Core Audio Types
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:numberOfChannels:)

*Initializer*

Initialize an `AudioBuffer` from an `UnsafeMutableBufferPointer<Element>`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<Element>(_ typedBuffer: UnsafeMutableBufferPointer<Element>, numberOfChannels: Int)
```
