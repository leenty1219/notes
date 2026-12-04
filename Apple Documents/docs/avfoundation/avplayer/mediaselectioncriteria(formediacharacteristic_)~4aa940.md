---
title: "mediaSelectionCriteria(forMediaCharacteristic:)"
path: /documentation/avfoundation/avplayer/mediaselectioncriteria(formediacharacteristic:)
url: https://developer.apple.com/documentation/avfoundation/avplayer/mediaselectioncriteria(formediacharacteristic:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# mediaSelectionCriteria(forMediaCharacteristic:)

*Instance Method*

Returns the automatic selection criteria for media items with the specified media characteristic.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func mediaSelectionCriteria(forMediaCharacteristic mediaCharacteristic: AVMediaCharacteristic) -> AVPlayerMediaSelectionCriteria?
```

## Parameters

- `mediaCharacteristic`: The media characteristic for which the selection criteria is to be returned. Supported values include [`audible`](../avmediacharacteristic/audible.md), [`legible`](../avmediacharacteristic/legible.md), and [`visual`](../avmediacharacteristic/visual.md).

## Return Value

The [`AVPlayerMediaSelectionCriteria`](../avplayermediaselectioncriteria.md) for `mediaCharacteristic`.

## See Also

### Configuring media selection criteria

- [`appliesMediaSelectionCriteriaAutomatically`](appliesmediaselectioncriteriaautomatically.md) — A Boolean value that indicates whether the receiver should apply the current selection criteria automatically to player items.
- [`setMediaSelectionCriteria(_:forMediaCharacteristic:)`](setmediaselectioncriteria(__formediacharacteristic_)~f3b115.md) — Applies automatic selection criteria for media that has the specified media characteristic.
