---
title: "appliesMediaSelectionCriteriaAutomatically"
path: /documentation/avfoundation/avplayer/appliesmediaselectioncriteriaautomatically
url: https://developer.apple.com/documentation/avfoundation/avplayer/appliesmediaselectioncriteriaautomatically
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# appliesMediaSelectionCriteriaAutomatically

*Instance Property*

A Boolean value that indicates whether the receiver should apply the current selection criteria automatically to player items.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated var appliesMediaSelectionCriteriaAutomatically: Bool { get set }
```

## Mentioned in

- [Selecting subtitles and alternative audio tracks](../selecting-subtitles-and-alternative-audio-tracks.md)

## Discussion

By default, the `AVPlayer` instance applies selection criteria based on system accessibility preferences. To override the default criteria for any media selection group, use [`setMediaSelectionCriteria(_:forMediaCharacteristic:)`](setmediaselectioncriteria(__formediacharacteristic_)~f3b115.md).

> **Note**
>
>  For clients linked against the iOS 7.0 and later or against the macOS 10.9 and later, the default is [`true`](../../swift/true.md). For all others, the default is [`false`](../../swift/false.md).

## See Also

### Configuring media selection criteria

- [`mediaSelectionCriteria(forMediaCharacteristic:)`](mediaselectioncriteria(formediacharacteristic_)~4aa940.md) — Returns the automatic selection criteria for media items with the specified media characteristic.
- [`setMediaSelectionCriteria(_:forMediaCharacteristic:)`](setmediaselectioncriteria(__formediacharacteristic_)~f3b115.md) — Applies automatic selection criteria for media that has the specified media characteristic.
