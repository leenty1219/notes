---
title: "volume"
path: /documentation/avfoundation/avcaptureaudiopreviewoutput/volume
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiopreviewoutput/volume
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# volume

*Instance Property*

The output volume of the audio preview.

**Availability:** macOS 10.7+

```swift
var volume: Float { get set }
```

## Discussion

A value of `1.0` indicates maximum volume, and a value of `0.0` mutes the audio preview.

## See Also

### Configuring the output

- [`outputDeviceUniqueID`](outputdeviceuniqueid.md) — The unique identifier of the Core Audio output device to use for audio preview.
