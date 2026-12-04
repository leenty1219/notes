---
title: "audioOutputDeviceUniqueID"
path: /documentation/avfoundation/avplayer/audiooutputdeviceuniqueid
url: https://developer.apple.com/documentation/avfoundation/avplayer/audiooutputdeviceuniqueid
kind: property
module: AVFoundation
platforms: "macOS 10.9+"
---

# audioOutputDeviceUniqueID

*Instance Property*

Specifies the unique ID of the Core Audio output device used to play audio.

**Availability:** macOS 10.9+

```swift
nonisolated var audioOutputDeviceUniqueID: String? { get set }
```

## Discussion

The default value of this property is `nil`, indicating that the default audio output device is used. Otherwise the value of this property is a string containing the unique ID of the Core Audio output device to be used for audio output.

Core Audio’s [`kAudioDevicePropertyDeviceUID`](../../coreaudio/kaudiodevicepropertydeviceuid.md) is a suitable source of audio output device unique IDs.

## See Also

### Configuring audio and video devices

- [`preferredVideoDecoderGPURegistryID`](preferredvideodecodergpuregistryid.md) — The registry identifier for the GPU used for video decoding.
