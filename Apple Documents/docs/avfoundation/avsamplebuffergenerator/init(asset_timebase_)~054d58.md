---
title: "init(asset:timebase:)"
path: /documentation/avfoundation/avsamplebuffergenerator/init(asset:timebase:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffergenerator/init(asset:timebase:)
kind: init
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(asset:timebase:)

*Initializer*

Creates a new sample buffer generator.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(asset: AVAsset, timebase: CMTimebase?)
```

## Parameters

- `asset`: The asset.
- `timebase`: If `NULL`, requests will be handled synchronously.

## Return Value

An initialized `AVSampleBufferGenerator` instance.
