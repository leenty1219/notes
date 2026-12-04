---
title: "outputDeviceUniqueID"
path: /documentation/avfoundation/avcaptureaudiopreviewoutput/outputdeviceuniqueid
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiopreviewoutput/outputdeviceuniqueid
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# outputDeviceUniqueID

*Instance Property*

The unique identifier of the Core Audio output device to use for audio preview.

**Availability:** macOS 10.7+

```swift
var outputDeviceUniqueID: String? { get set }
```

## Discussion

Set the value to the unique identifier of the audio output device, or `nil` to use default system output.

## See Also

### Configuring the output

- [`volume`](volume.md) — The output volume of the audio preview.
