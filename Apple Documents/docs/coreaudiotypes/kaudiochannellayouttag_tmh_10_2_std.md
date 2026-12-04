---
title: "kAudioChannelLayoutTag_TMH_10_2_std"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_tmh_10_2_std
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_tmh_10_2_std
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_TMH_10_2_std

*Global Variable*

A TMH 10.2 multiple-channel surround-based layout .

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_TMH_10_2_std: AudioChannelLayoutTag { get }
```

## Discussion

Your channels must be laid out in the following order:

- Left
- Right
- Center
- Vertical height center
- Left surround direct
- Right surround direct
- Left surround
- Right surround
- Vertical height left
- Vertical height right
- Left wide
- Right wide
- Center surround direct
- Center surround
- Low-frequency effects 1
- Low-frequency effects 2

## See Also

### Surround Based Layouts

- [`kAudioChannelLayoutTag_AudioUnit_5_0`](kaudiochannellayouttag_audiounit_5_0.md) — A 5-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_6_0`](kaudiochannellayouttag_audiounit_6_0.md) — A 6-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_7_0`](kaudiochannellayouttag_audiounit_7_0.md) — A 7-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_7_0_Front`](kaudiochannellayouttag_audiounit_7_0_front.md) — An alternate 7-channel surround-based layout, for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_5_1`](kaudiochannellayouttag_audiounit_5_1.md) — A 5.1-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_6_1`](kaudiochannellayouttag_audiounit_6_1.md) — A 6.1-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_7_1`](kaudiochannellayouttag_audiounit_7_1.md) — A 7.1-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_7_1_Front`](kaudiochannellayouttag_audiounit_7_1_front.md) — A 7.1-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_TMH_10_2_full`](kaudiochannellayouttag_tmh_10_2_full.md) — An extended TMH 10.2 multiple-channel surround-based layout, recommended for use by audio units.
