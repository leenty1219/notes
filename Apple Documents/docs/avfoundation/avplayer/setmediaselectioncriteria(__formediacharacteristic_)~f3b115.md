---
title: "setMediaSelectionCriteria(_:forMediaCharacteristic:)"
path: /documentation/avfoundation/avplayer/setmediaselectioncriteria(_:formediacharacteristic:)
url: https://developer.apple.com/documentation/avfoundation/avplayer/setmediaselectioncriteria(_:formediacharacteristic:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# setMediaSelectionCriteria(_:forMediaCharacteristic:)

*Instance Method*

Applies automatic selection criteria for media that has the specified media characteristic.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func setMediaSelectionCriteria(_ criteria: AVPlayerMediaSelectionCriteria?, forMediaCharacteristic mediaCharacteristic: AVMediaCharacteristic)
```

## Parameters

- `criteria`: An instance of [`AVPlayerMediaSelectionCriteria`](../avplayermediaselectioncriteria.md) that specifies the selection criteria.
- `mediaCharacteristic`: The media characteristic for which the selection criteria are to be applied. Supported values include [`audible`](../avmediacharacteristic/audible.md), [`legible`](../avmediacharacteristic/legible.md), and [`visual`](../avmediacharacteristic/visual.md). See Media Characteristics in the `AVFoundation Constants`.

## Discussion

Criteria will be applied to an [`AVPlayerItem`](../avplayeritem.md) instance when:

- It is made ready to play.
- Specific media selections are made by the [`AVPlayerItem`](../avplayeritem.md) instance using the method [`select(_:in:)`](../avplayeritem/select(__in_)~66206a.md) in a different group. The automatic choice in one group may be influenced by a specific selection in another group.
- Underlying system preferences change, e.g. system language, accessibility captions.

Specific selections made by the [`AVPlayerItem`](../avplayeritem.md) instance using the method [`select(_:in:)`](../avplayeritem/select(__in_)~66206a.md) method within any group will override automatic selection in that group until the player item receives a [`selectMediaOptionAutomatically(in:)`](../avplayeritem/selectmediaoptionautomatically(in_)~bcc636.md) message.

## See Also

### Configuring media selection criteria

- [`appliesMediaSelectionCriteriaAutomatically`](appliesmediaselectioncriteriaautomatically.md) — A Boolean value that indicates whether the receiver should apply the current selection criteria automatically to player items.
- [`mediaSelectionCriteria(forMediaCharacteristic:)`](mediaselectioncriteria(formediacharacteristic_)~4aa940.md) — Returns the automatic selection criteria for media items with the specified media characteristic.
