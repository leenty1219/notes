---
title: "audioSettings"
path: /documentation/avfoundation/avcaptureaudiofileoutput/audiosettings
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiofileoutput/audiosettings
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# audioSettings

*Instance Property*

The settings used to decode or re-encode audio before it is output by the receiver.

**Availability:** macOS 10.7+

```swift
var audioSettings: [String : Any]? { get set }
```

## Discussion

The value of this property is a dictionary containing values for audio settings keys defined in `AVAudioSettings.h`. If you set the value of this property to `nil`, the output vends samples in their device native format.

## See Also

### Configuring output

- [`metadata`](metadata.md) — A collection of metadata to be written to the receiver’s output files.
