---
title: "kAudioChannelLayoutTag_MPEG_7_1_B"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_mpeg_7_1_b
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_mpeg_7_1_b
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_MPEG_7_1_B

*Global Variable*

An MPEG 7.1-channel, configuration B, audio layout.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_MPEG_7_1_B: AudioChannelLayoutTag { get }
```

## Discussion

See ISO/IEC 13818-7 MPEG2-AAC, Table 3.1 for more information. Your channels must be laid out in the following order:

- Center
- Left center
- Right center
- Left
- Right
- Left surround
- Right surround
- Low-frequency effects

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
