---
title: "preferredCustomMediaSelectionSchemes"
path: /documentation/avfoundation/avplayeritem/preferredcustommediaselectionschemes
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/preferredcustommediaselectionschemes
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# preferredCustomMediaSelectionSchemes

*Instance Property*

Indicates the AVCustomMediaSelectionSchemes of AVMediaSelectionGroups of the receiver’s asset with which an associated UI implementation should configure its interface for media selection.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var preferredCustomMediaSelectionSchemes: [AVCustomMediaSelectionScheme] { get set }
```

## Discussion

Recommended usage: if use of a custom media selection scheme is desired, set this property before either replacing an AVPlayer’s current item with the receiver or adding the receiver to an AVQueuePlayer’s play queue. This will satisfy requirements of UI implementations that commit to a configuration of UI elements as the receiver becomes ready to play.

## See Also

### Selecting media options

- [`select(_:for:)`](select(__for_)~c21d6a.md) — When the associated AVPlayer’s appliesMediaSelectionCriteriaAutomatically property is set to YES, configures the player item to prefer a particular presentation setting, replacing any previous preference for settings of the same media pr...
- [`effectiveMediaPresentationSettings(for:)`](effectivemediapresentationsettings(for_)~2aa12a.md) — Indicates the media presentation settings with media characteristics that are possessed by the currently selected AVMediaSelectionOption in the specified AVMediaSelectionGroup.
- [`selectMediaPresentationLanguage(_:for:)`](selectmediapresentationlanguage(__for_)~adc914.md) — When the associated AVPlayer’s appliesMediaSelectionCriteriaAutomatically property is set to YES, configures the player item to prefer a particular language, replacing any previous preference for available languages of the specified grou...
- [`selectedMediaPresentationLanguage(for:)`](selectedmediapresentationlanguage(for_)~3b59bd.md) — Returns the selected media presentation language for the specified media selection group, if any language has previously been selected via use of -selectMediaPresentationLanguages:forMediaSelectionGroup:.
- [`selectedMediaPresentationSettings(for:)`](selectedmediapresentationsettings(for_)~45b87c.md) — Indicates the media presentation settings that have most recently been selected for each AVMediaPresentationSelector of the AVCustomMediaSelectionScheme of the specified AVMediaSelectionGroup.
- [`currentMediaSelection`](currentmediaselection.md) — The current media selections for each of the receiver’s media selection groups.
- [`select(_:in:)`](select(__in_)~66206a.md) — Selects a media option in a given media selection group and deselects all other options in that group.
- [`selectMediaOptionAutomatically(in:)`](selectmediaoptionautomatically(in_)~bcc636.md) — Selects the media option in the specified media selection group that best matches the receiver’s automatic selection criteria.
