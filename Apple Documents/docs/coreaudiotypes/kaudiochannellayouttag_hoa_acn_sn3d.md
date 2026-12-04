---
title: "kAudioChannelLayoutTag_HOA_ACN_SN3D"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_hoa_acn_sn3d
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_hoa_acn_sn3d
kind: var
module: Core Audio Types
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# kAudioChannelLayoutTag_HOA_ACN_SN3D

*Global Variable*

A Higher-order Ambisonics, Schmidt semi-normalization audio layout.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kAudioChannelLayoutTag_HOA_ACN_SN3D: AudioChannelLayoutTag { get }
```

## Discussion

This tag needs to be `OR`ed with the number of HOA components, not the HOA order.

## See Also

### HOA Defined Layouts

- [`kAudioChannelLayoutTag_HOA_ACN_N3D`](kaudiochannellayouttag_hoa_acn_n3d.md) — A Higher-order Ambisonics, full 3D normalization audio layout.
