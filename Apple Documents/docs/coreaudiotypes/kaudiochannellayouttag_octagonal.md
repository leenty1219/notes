---
title: "kAudioChannelLayoutTag_Octagonal"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_octagonal
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_octagonal
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_Octagonal

*Global Variable*

An octagonal audio layout.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_Octagonal: AudioChannelLayoutTag { get }
```

## Discussion

An octagonal recording uses a 45° loudspeaker separation layout. Your channels must be laid out in the following order:

- Left
- Right
- Left surround
- Right surround
- Center
- Center surround
- Left wide
- Right wide

## See Also

### General Layouts

- [`kAudioChannelLayoutTag_UseChannelDescriptions`](kaudiochannellayouttag_usechanneldescriptions.md) — An array of audio channel description structures that defines the layout mapping.
- [`kAudioChannelLayoutTag_UseChannelBitmap`](kaudiochannellayouttag_usechannelbitmap.md) — A bitmap that defines the layout mapping.
- [`kAudioChannelLayoutTag_Mono`](kaudiochannellayouttag_mono.md) — A standard monophonic stream.
- [`kAudioChannelLayoutTag_Stereo`](kaudiochannellayouttag_stereo.md) — A standard stereophonic stream.
- [`kAudioChannelLayoutTag_StereoHeadphones`](kaudiochannellayouttag_stereoheadphones.md) — A standard stereo stream; headphone playback implied.
- [`kAudioChannelLayoutTag_MatrixStereo`](kaudiochannellayouttag_matrixstereo.md) — A matrix-encoded stereo stream.
- [`kAudioChannelLayoutTag_MidSide`](kaudiochannellayouttag_midside.md) — A middle and side channel audio layout.
- [`kAudioChannelLayoutTag_XY`](kaudiochannellayouttag_xy.md) — A coincident, angled microphone pair.
- [`kAudioChannelLayoutTag_Binaural`](kaudiochannellayouttag_binaural.md) — A binaural stereo audio layout.
- [`kAudioChannelLayoutTag_Ambisonic_B_Format`](kaudiochannellayouttag_ambisonic_b_format.md) — An ambisonic B-format audio layout.
- [`kAudioChannelLayoutTag_Quadraphonic`](kaudiochannellayouttag_quadraphonic.md) — A quadraphonic audio layout.
- [`kAudioChannelLayoutTag_Pentagonal`](kaudiochannellayouttag_pentagonal.md) — A pentalgonal audio layout.
- [`kAudioChannelLayoutTag_Hexagonal`](kaudiochannellayouttag_hexagonal.md) — A hexagonal audio layout.
- [`kAudioChannelLayoutTag_Cube`](kaudiochannellayouttag_cube.md) — A cubic audio layout.
