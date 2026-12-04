---
title: "kAudioChannelLayoutTag_DiscreteInOrder"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_discreteinorder
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_discreteinorder
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_DiscreteInOrder

*Global Variable*

A tag used to map input channels to output channels without changing the channel order.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_DiscreteInOrder: AudioChannelLayoutTag { get }
```

## Discussion

This tag needs to be `OR`ed with the actual number of channels.

## See Also

### General Information Tags

- [`kAudioChannelLayoutTag_Unknown`](kaudiochannellayouttag_unknown.md) — The channel layout is unknown.
