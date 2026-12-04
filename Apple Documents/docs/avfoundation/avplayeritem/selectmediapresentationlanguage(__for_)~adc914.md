---
title: "selectMediaPresentationLanguage(_:for:)"
path: /documentation/avfoundation/avplayeritem/selectmediapresentationlanguage(_:for:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/selectmediapresentationlanguage(_:for:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# selectMediaPresentationLanguage(_:for:)

*Instance Method*

When the associated AVPlayer’s appliesMediaSelectionCriteriaAutomatically property is set to YES, configures the player item to prefer a particular language, replacing any previous preference for available languages of the specified group’s custom media selection scheme.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func selectMediaPresentationLanguage(_ language: String, for mediaSelectionGroup: AVMediaSelectionGroup)
```

## Parameters

- `mediaSelectionGroup`: The media selection group, obtained from the receiver’s asset, to which the specified setting is to be applied.

## Discussion

Overrides preferences for languages specified by the AVPlayer’s current media selection criteria. This method has no effect when the associated AVPlayer’s appliesMediaSelectionCriteriaAutomatically property has a value of NO, in which case you must use -selectMediaOption:inMediaSelectionGroup: instead in order to alter the presentation state of the media.

## See Also

### Selecting media options

- [`select(_:for:)`](select(__for_)~c21d6a.md) — When the associated AVPlayer’s appliesMediaSelectionCriteriaAutomatically property is set to YES, configures the player item to prefer a particular presentation setting, replacing any previous preference for settings of the same media pr...
- [`preferredCustomMediaSelectionSchemes`](preferredcustommediaselectionschemes.md) — Indicates the AVCustomMediaSelectionSchemes of AVMediaSelectionGroups of the receiver’s asset with which an associated UI implementation should configure its interface for media selection.
- [`effectiveMediaPresentationSettings(for:)`](effectivemediapresentationsettings(for_)~2aa12a.md) — Indicates the media presentation settings with media characteristics that are possessed by the currently selected AVMediaSelectionOption in the specified AVMediaSelectionGroup.
- [`selectedMediaPresentationLanguage(for:)`](selectedmediapresentationlanguage(for_)~3b59bd.md) — Returns the selected media presentation language for the specified media selection group, if any language has previously been selected via use of -selectMediaPresentationLanguages:forMediaSelectionGroup:.
- [`selectedMediaPresentationSettings(for:)`](selectedmediapresentationsettings(for_)~45b87c.md) — Indicates the media presentation settings that have most recently been selected for each AVMediaPresentationSelector of the AVCustomMediaSelectionScheme of the specified AVMediaSelectionGroup.
- [`currentMediaSelection`](currentmediaselection.md) — The current media selections for each of the receiver’s media selection groups.
- [`select(_:in:)`](select(__in_)~66206a.md) — Selects a media option in a given media selection group and deselects all other options in that group.
- [`selectMediaOptionAutomatically(in:)`](selectmediaoptionautomatically(in_)~bcc636.md) — Selects the media option in the specified media selection group that best matches the receiver’s automatic selection criteria.
