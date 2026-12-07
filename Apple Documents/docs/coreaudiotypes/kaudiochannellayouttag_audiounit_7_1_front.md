---
title: "kAudioChannelLayoutTag_AudioUnit_7_1_Front"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_audiounit_7_1_front
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_audiounit_7_1_front
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_AudioUnit_7_1_Front

*Global Variable*

A 7.1-channel surround-based layout, recommended for use by audio units.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_AudioUnit_7_1_Front: AudioChannelLayoutTag { get }
```

## Discussion

Your channels must be laid out in the following order:

- Left
- Right
- Center
- Low-frequency effects
- Left surround
- Right surround
- Left center
- Right center

## See Also

### Surround Based Layouts

- [`kAudioChannelLayoutTag_AudioUnit_5_0`](kaudiochannellayouttag_audiounit_5_0.md) — A 5-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_6_0`](kaudiochannellayouttag_audiounit_6_0.md) — A 6-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_7_0`](kaudiochannellayouttag_audiounit_7_0.md) — A 7-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_7_0_Front`](kaudiochannellayouttag_audiounit_7_0_front.md) — An alternate 7-channel surround-based layout, for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_5_1`](kaudiochannellayouttag_audiounit_5_1.md) — A 5.1-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_6_1`](kaudiochannellayouttag_audiounit_6_1.md) — A 6.1-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_AudioUnit_7_1`](kaudiochannellayouttag_audiounit_7_1.md) — A 7.1-channel surround-based layout, recommended for use by audio units.
- [`kAudioChannelLayoutTag_TMH_10_2_std`](kaudiochannellayouttag_tmh_10_2_std.md) — A TMH 10.2 multiple-channel surround-based layout .
- [`kAudioChannelLayoutTag_TMH_10_2_full`](kaudiochannellayouttag_tmh_10_2_full.md) — An extended TMH 10.2 multiple-channel surround-based layout, recommended for use by audio units.
