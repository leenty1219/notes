---
title: "finish()"
path: /documentation/avfoundation/avassetwriterinput/taggedpixelbuffergroupreceiver/finish()
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/taggedpixelbuffergroupreceiver/finish()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# finish()

*Instance Method*

Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
func finish()
```

## See Also

### Appending tagged buffers

- [`append(_:with:)`](append(__with_)~c843b7.md) — Suspends until the input is ready for more media data, then appends the tagged pixel buffers.
- [`appendImmediately(_:with:)`](appendimmediately(__with_)~69b6db.md) — Appends the tagged pixel buffers synchronously if the input is ready for more media data.
