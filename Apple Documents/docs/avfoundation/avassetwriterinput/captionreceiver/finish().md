---
title: "finish()"
path: /documentation/avfoundation/avassetwriterinput/captionreceiver/finish()
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/captionreceiver/finish()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# finish()

*Instance Method*

Indicates to the AVAssetWriter that no more buffers will be appended to this receiver.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
func finish()
```

## See Also

### Appending captions

- [`append(_:)`](append(__)-4opbd~fd57b8.md) — Suspends until the input is ready for more media data, then appends the caption group.
- [`append(_:)`](append(__)-4wpi2~7bd23e.md) — Suspends until the input is ready for more media data, then appends the caption.
- [`appendImmediately(_:)`](appendimmediately(__)-7q21r~b52827.md) — Appends the caption group synchronously if the input is ready for more media data.
- [`appendImmediately(_:)`](appendimmediately(__)-9uy14~d5ed59.md) — Appends the caption synchronously if the input is ready for more media data.
