---
title: "audioSettings"
path: /documentation/avfoundation/avassetreaderaudiomixoutput/audiosettings
url: https://developer.apple.com/documentation/avfoundation/avassetreaderaudiomixoutput/audiosettings
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# audioSettings

*Instance Property*

The audio settings that the output uses.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var audioSettings: [String : Any]? { get }
```

## Discussion

The dictionary must contain values for the keys in [Linear PCM format settings](../linear-pcm-format-settings.md).

Setting the property value to `nil` indicates that the output returns audio samples in an uncompressed format.

## See Also

### Inspecting an output

- [`audioTracks`](audiotracks.md) — The tracks from which the output reads audio.
