---
title: "audioSettings"
path: /documentation/avfoundation/avcaptureaudiodataoutput/audiosettings
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiodataoutput/audiosettings
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# audioSettings

*Instance Property*

The settings used to decode or re-encode audio before it’s output.

**Availability:** macOS 10.7+

```swift
var audioSettings: [String : Any]! { get set }
```

## Discussion

The value of this property is a dictionary containing values for audio settings keys defined in [Audio settings](../audio-settings.md).

If the value of this property is `nil`, samples are output in their device native format.

## See Also

### Configuring audio capture

- [`recommendedAudioSettingsForAssetWriter(writingTo:)`](recommendedaudiosettingsforassetwriter(writingto_)~516df5.md) — Specifies the recommended settings for use with an `AVAssetWriterInput`.
- [`spatialAudioChannelLayoutTag`](spatialaudiochannellayouttag.md) — The audio channel layout tag of the audio sample buffers produced by the audio data output.
