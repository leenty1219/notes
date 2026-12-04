---
title: "isClosedCaptionDisplayEnabled"
path: /documentation/avfoundation/avplayer/isclosedcaptiondisplayenabled
url: https://developer.apple.com/documentation/avfoundation/avplayer/isclosedcaptiondisplayenabled
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 11.0), iPadOS 4.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0)"
---

# isClosedCaptionDisplayEnabled

*Instance Property*

A Boolean value that indicates whether the player uses closed captioning.

**Availability:** iOS 4.0+ (deprecated 11.0), iPadOS 4.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0)

```swift
var isClosedCaptionDisplayEnabled: Bool { get set }
```

## Discussion

The player displays closed captions in the following cases:

- Closed captions are present in the media and the value of `closedCaptionDisplayEnabled` is [`true`](../../swift/true.md), or
- A media selection option representing a stream of closed captions is selected in the legible media selection group.

> **Note**
>
>  It’s strongly recommended that you don’t rely on this property to control the display of closed captions and instead use the media selection capabilities of [`AVPlayer`](../avplayer.md) and [`AVPlayerItem`](../avplayeritem.md). The media selection API works equally well for displaying SDH subtitles as well as other kinds of content offering accessibility features. See [`select(_:in:)`](../avplayeritem/select(__in_)~66206a.md) for more details.
