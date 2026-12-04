---
title: "kAudioChannelLayoutTag_AAC_Octagonal"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_aac_octagonal
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_aac_octagonal
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_AAC_Octagonal

*Global Variable*

An AAC 8-channel surround-based layout.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_AAC_Octagonal: AudioChannelLayoutTag { get }
```

## Discussion

Your channels must be laid out in the following order:

- Center
- Left
- Right
- Left surround
- Right surround
- Left rear surround
- Right rear surround
- Center surround

## See Also

### AAC Defined Layouts

- [`kAudioChannelLayoutTag_AAC_3_0`](kaudiochannellayouttag_aac_3_0.md) — An AAC 3-channel audio layout.
- [`kAudioChannelLayoutTag_AAC_Quadraphonic`](kaudiochannellayouttag_aac_quadraphonic.md) — An AAC quadraphonic surround-based layout.
- [`kAudioChannelLayoutTag_AAC_4_0`](kaudiochannellayouttag_aac_4_0.md) — An AAC 4-channel surround-based layout.
- [`kAudioChannelLayoutTag_AAC_5_0`](kaudiochannellayouttag_aac_5_0.md) — An AAC 5-channel surround-based layout.
- [`kAudioChannelLayoutTag_AAC_5_1`](kaudiochannellayouttag_aac_5_1.md) — An AAC 5.1-channel surround-based layout.
- [`kAudioChannelLayoutTag_AAC_6_0`](kaudiochannellayouttag_aac_6_0.md) — An AAC 6-channel surround-based layout.
- [`kAudioChannelLayoutTag_AAC_6_1`](kaudiochannellayouttag_aac_6_1.md) — An AAC 6.1-channel surround-based layout.
- [`kAudioChannelLayoutTag_AAC_7_0`](kaudiochannellayouttag_aac_7_0.md) — An AAC 7-channel surround-based layout.
- [`kAudioChannelLayoutTag_AAC_7_1`](kaudiochannellayouttag_aac_7_1.md) — An AAC 7.1-channel surround-based layout.
- [`kAudioChannelLayoutTag_AAC_7_1_B`](kaudiochannellayouttag_aac_7_1_b.md) — An AAC 7.1-channel, configuration B, surround-based layout.
- [`kAudioChannelLayoutTag_AAC_7_1_C`](kaudiochannellayouttag_aac_7_1_c.md) — An AAC 7.1-channel, configuration C, surround-based layout.
