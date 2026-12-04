---
title: "appendImmediately(_:)"
path: /documentation/avfoundation/avassetwriterinput/samplebufferreceiver/appendimmediately(_:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/samplebufferreceiver/appendimmediately(_:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# appendImmediately(_:)

*Instance Method*

Appends the sample buffer synchronously if the input is ready for more media data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func appendImmediately(_ sampleBuffer: CMReadySampleBuffer<CMSampleBuffer.DynamicContent>) throws -> Bool
```

## Parameters

- `sampleBuffer`: The sample buffer to be appended

## Return Value

Returns true if the append was successful, false if the input was not ready for more media data.

## Discussion

> **Throws**
>
> An error if the underlying writer failed.

## See Also

### Appending samples

- [`append(_:)`](append(__)~1fd0af.md) — Suspends until the input is ready for more media data, then appends the sample buffer.
- [`finish()`](finish().md) — Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.
