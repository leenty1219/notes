---
title: "kAudioChannelLayoutTag_SMPTE_DTV"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_smpte_dtv
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_smpte_dtv
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_SMPTE_DTV

*Global Variable*

An SMPTE DTV audio layout.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_SMPTE_DTV: AudioChannelLayoutTag { get }
```

## Discussion

This tag is equivalent to [`kAudioChannelLayoutTag_ITU_3_2_1`](kaudiochannellayouttag_itu_3_2_1.md) plus a matrix encoded stereo mix. Your channels must be laid out in the following order:

- Left
- Right
- Center
- Low-frequency effects
- Left surround
- Right surround
- Left matrix total
- Right matrix total

## See Also

### MPEG Defined Layouts

- [`kAudioChannelLayoutTag_MPEG_1_0`](kaudiochannellayouttag_mpeg_1_0.md) — An MPEG 1-channel audio layout.
- [`kAudioChannelLayoutTag_MPEG_2_0`](kaudiochannellayouttag_mpeg_2_0.md) — An MPEG 2-channel audio layout.
- [`kAudioChannelLayoutTag_MPEG_3_0_A`](kaudiochannellayouttag_mpeg_3_0_a.md) — An MPEG 3-channel, configuration A, audio layout.
- [`kAudioChannelLayoutTag_MPEG_3_0_B`](kaudiochannellayouttag_mpeg_3_0_b.md) — An MPEG 3-channel, configuration B, audio layout.
- [`kAudioChannelLayoutTag_MPEG_4_0_A`](kaudiochannellayouttag_mpeg_4_0_a.md) — An MPEG 4-channel, configuration A, audio layout.
- [`kAudioChannelLayoutTag_MPEG_4_0_B`](kaudiochannellayouttag_mpeg_4_0_b.md) — An MPEG 4-channel, configuration B, audio layout
- [`kAudioChannelLayoutTag_MPEG_5_0_A`](kaudiochannellayouttag_mpeg_5_0_a.md) — An MPEG 5-channel, configuration A, audio layout.
- [`kAudioChannelLayoutTag_MPEG_5_0_B`](kaudiochannellayouttag_mpeg_5_0_b.md) — An MPEG 5-channel, configuration B, audio layout.
- [`kAudioChannelLayoutTag_MPEG_5_0_C`](kaudiochannellayouttag_mpeg_5_0_c.md) — An MPEG 5-channel, configuration C, audio layout.
- [`kAudioChannelLayoutTag_MPEG_5_0_D`](kaudiochannellayouttag_mpeg_5_0_d.md) — An MPEG 5-channel, configuration D, audio layout.
- [`kAudioChannelLayoutTag_MPEG_5_0_E`](kaudiochannellayouttag_mpeg_5_0_e.md) — 5 channels, L R Rls Rrs C
- [`kAudioChannelLayoutTag_MPEG_5_1_A`](kaudiochannellayouttag_mpeg_5_1_a.md) — An MPEG 5.1-channel, configuration A, audio layout.
- [`kAudioChannelLayoutTag_MPEG_5_1_B`](kaudiochannellayouttag_mpeg_5_1_b.md) — An MPEG 5.1-channel, configuration B, audio layout.
- [`kAudioChannelLayoutTag_MPEG_5_1_C`](kaudiochannellayouttag_mpeg_5_1_c.md) — An MPEG 5.1-channel, configuration C, audio layout.
- [`kAudioChannelLayoutTag_MPEG_5_1_D`](kaudiochannellayouttag_mpeg_5_1_d.md) — An MPEG 5.1-channel, configuration D, audio layout.
