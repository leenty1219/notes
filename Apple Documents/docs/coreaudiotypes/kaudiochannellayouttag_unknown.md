---
title: "kAudioChannelLayoutTag_Unknown"
path: /documentation/coreaudiotypes/kaudiochannellayouttag_unknown
url: https://developer.apple.com/documentation/coreaudiotypes/kaudiochannellayouttag_unknown
kind: var
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# kAudioChannelLayoutTag_Unknown

*Global Variable*

The channel layout is unknown.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var kAudioChannelLayoutTag_Unknown: AudioChannelLayoutTag { get }
```

## Discussion

This tag needs to be `OR`ed with the actual number of channels.

## See Also

### General Information Tags

- [`kAudioChannelLayoutTag_DiscreteInOrder`](kaudiochannellayouttag_discreteinorder.md) — A tag used to map input channels to output channels without changing the channel order.
