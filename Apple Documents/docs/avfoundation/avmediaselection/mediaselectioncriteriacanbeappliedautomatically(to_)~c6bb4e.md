---
title: "mediaSelectionCriteriaCanBeAppliedAutomatically(to:)"
path: /documentation/avfoundation/avmediaselection/mediaselectioncriteriacanbeappliedautomatically(to:)
url: https://developer.apple.com/documentation/avfoundation/avmediaselection/mediaselectioncriteriacanbeappliedautomatically(to:)
kind: method
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# mediaSelectionCriteriaCanBeAppliedAutomatically(to:)

*Instance Method*

Indicates whether the specified media selection group is subject to automatic media selection.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func mediaSelectionCriteriaCanBeAppliedAutomatically(to mediaSelectionGroup: AVMediaSelectionGroup) -> Bool
```

## Parameters

- `mediaSelectionGroup`: A media selection group obtained from the associated asset.

## Return Value

A Boolean value indicating whether the group is subject to automatic media selection.

## Discussion

The automatic application of media selection criteria is suspended in any group in which a specific selection has been made by calling [`select(_:in:)`](../avplayeritem/select(__in_)~66206a.md) on the current [`AVPlayerItem`](../avplayeritem.md).

## See Also

### Inspecting the media selection

- [`selectedMediaOption(in:)`](selectedmediaoption(in_)~a14c58.md) — Returns the media selection option that’s currently selected in the specified group.
