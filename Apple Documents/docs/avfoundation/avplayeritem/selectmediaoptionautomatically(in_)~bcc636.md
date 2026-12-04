---
title: "selectMediaOptionAutomatically(in:)"
path: /documentation/avfoundation/avplayeritem/selectmediaoptionautomatically(in:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/selectmediaoptionautomatically(in:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# selectMediaOptionAutomatically(in:)

*Instance Method*

Selects the media option in the specified media selection group that best matches the receiver’s automatic selection criteria.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func selectMediaOptionAutomatically(in mediaSelectionGroup: AVMediaSelectionGroup)
```

## Parameters

- `mediaSelectionGroup`: The media selection group, obtained from the receiver’s [`asset`](asset.md), that contains the specified option.

## Discussion

This method has no effect unless the [`appliesMediaSelectionCriteriaAutomatically`](../avplayer/appliesmediaselectioncriteriaautomatically.md) property of the associated [`AVPlayer`](../avplayer.md) is [`true`](../../swift/true.md) and unless automatic media selection has previously been overridden by invoking [`select(_:in:)`](select(__in_)~66206a.md).

## See Also

### Selecting media options

- [`select(_:for:)`](select(__for_)~c21d6a.md) — When the associated AVPlayer’s appliesMediaSelectionCriteriaAutomatically property is set to YES, configures the player item to prefer a particular presentation setting, replacing any previous preference for settings of the same media pr...
- [`preferredCustomMediaSelectionSchemes`](preferredcustommediaselectionschemes.md) — Indicates the AVCustomMediaSelectionSchemes of AVMediaSelectionGroups of the receiver’s asset with which an associated UI implementation should configure its interface for media selection.
- [`effectiveMediaPresentationSettings(for:)`](effectivemediapresentationsettings(for_)~2aa12a.md) — Indicates the media presentation settings with media characteristics that are possessed by the currently selected AVMediaSelectionOption in the specified AVMediaSelectionGroup.
- [`selectMediaPresentationLanguage(_:for:)`](selectmediapresentationlanguage(__for_)~adc914.md) — When the associated AVPlayer’s appliesMediaSelectionCriteriaAutomatically property is set to YES, configures the player item to prefer a particular language, replacing any previous preference for available languages of the specified grou...
- [`selectedMediaPresentationLanguage(for:)`](selectedmediapresentationlanguage(for_)~3b59bd.md) — Returns the selected media presentation language for the specified media selection group, if any language has previously been selected via use of -selectMediaPresentationLanguages:forMediaSelectionGroup:.
- [`selectedMediaPresentationSettings(for:)`](selectedmediapresentationsettings(for_)~45b87c.md) — Indicates the media presentation settings that have most recently been selected for each AVMediaPresentationSelector of the AVCustomMediaSelectionScheme of the specified AVMediaSelectionGroup.
- [`currentMediaSelection`](currentmediaselection.md) — The current media selections for each of the receiver’s media selection groups.
- [`select(_:in:)`](select(__in_)~66206a.md) — Selects a media option in a given media selection group and deselects all other options in that group.
