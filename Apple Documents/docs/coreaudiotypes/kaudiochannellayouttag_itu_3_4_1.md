---
title: "kAudioChannelLayoutTag_ITU_3_4_1"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_itu_3_4_1
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_itu_3_4_1
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_ITU_3_4_1

*Global Variable*

An ITU 3.4.1-channel audio layout.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_ITU_3_4_1: AudioChannelLayoutTag { get }
```

## Discussion

Your channels must be laid out in the following order:

- Left
- Right
- Center
- Low-frequency effects
- Left surround
- Right surround
- Left rear surround
- Right rear surround

## See Also

### ITU Defined Layouts

- [`kAudioChannelLayoutTag_ITU_1_0`](kaudiochannellayouttag_itu_1_0.md) — An ITU 1-channel audio layout.
- [`kAudioChannelLayoutTag_ITU_2_0`](kaudiochannellayouttag_itu_2_0.md) — An ITU 2-channel audio layout.
- [`kAudioChannelLayoutTag_ITU_2_1`](kaudiochannellayouttag_itu_2_1.md) — An ITU 2.1-channel audio layout.
- [`kAudioChannelLayoutTag_ITU_2_2`](kaudiochannellayouttag_itu_2_2.md) — An ITU 2.2-channel audio layout.
- [`kAudioChannelLayoutTag_ITU_3_0`](kaudiochannellayouttag_itu_3_0.md) — An ITU 3-channel audio layout.
- [`kAudioChannelLayoutTag_ITU_3_1`](kaudiochannellayouttag_itu_3_1.md) — An ITU 3.1-channel audio layout.
- [`kAudioChannelLayoutTag_ITU_3_2`](kaudiochannellayouttag_itu_3_2.md) — An ITU 3.2-channel audio layout.
- [`kAudioChannelLayoutTag_ITU_3_2_1`](kaudiochannellayouttag_itu_3_2_1.md) — An ITU 3.2.1-channel audio layout.
