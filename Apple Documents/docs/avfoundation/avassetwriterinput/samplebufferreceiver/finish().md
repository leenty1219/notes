---
title: "finish()"
path: /documentation/avfoundation/avassetwriterinput/samplebufferreceiver/finish()
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/samplebufferreceiver/finish()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# finish()

*Instance Method*

Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func finish()
```

## See Also

### Appending samples

- [`append(_:)`](append(__)~1fd0af.md) — Suspends until the input is ready for more media data, then appends the sample buffer.
- [`appendImmediately(_:)`](appendimmediately(__)~73b704.md) — Appends the sample buffer synchronously if the input is ready for more media data.
