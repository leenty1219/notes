---
title: "init(primaryItem:identifier:date:templateItems:restrictions:resumptionOffset:playoutLimit:userDefinedAttributes:)"
path: /documentation/avfoundation/avplayerinterstitialevent/init(primaryitem:identifier:date:templateitems:restrictions:resumptionoffset:playoutlimit:userdefinedattributes:)
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/init(primaryitem:identifier:date:templateitems:restrictions:resumptionoffset:playoutlimit:userdefinedattributes:)
kind: init
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(primaryItem:identifier:date:templateItems:restrictions:resumptionOffset:playoutLimit:userDefinedAttributes:)

*Initializer*

Creates an interstitial event, with user-defined attributes, for the specified date.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
convenience init(primaryItem: AVPlayerItem, identifier: String?, date: Date, templateItems: [AVPlayerItem], restrictions: AVPlayerInterstitialEvent.Restrictions = [], resumptionOffset: CMTime = .indefinite, playoutLimit: CMTime = .invalid, userDefinedAttributes: [String : Any] = [:])
```

## Parameters

- `primaryItem`: The player item that represents the primary content. The item must contain an [`AVAsset`](../avasset.md) that provides intrinsic mappings from its timeline to real-time dates.
- `identifier`: An external identifier for the event.
- `date`: A date within the date range of the primary item that playback of interstitial content begins.
- `templateItems`: An array of player item configurations to use as templates for player items that play interstitial content.
- `restrictions`: Restrictions on access to playback controls during the event.
- `resumptionOffset`: The time offset for resuming playback of the primary content after interstitial content finishes. You can specify a definite time, or specify [`indefinite`](../../coremedia/cmtime/indefinite.md) to indicate that the effective resumption time offset needs to align with time elapsed during interstitial playback.
- `playoutLimit`: The time offset from the beginning of the interstitial when interstitial playback needs to end, if interstitial assets are longer. Pass a positive numeric value, or [`invalid`](../../coremedia/cmtime/invalid.md) to indicate no play out limit.
- `userDefinedAttributes`: Custom attributes to add to the event.

## See Also

### Creating an event

- [`init(primaryItem:time:)`](init(primaryitem_time_)~01a71b.md) — Creates an interstitial event for the specified time.
- [`init(primaryItem:date:)`](init(primaryitem_date_)~0edcb8.md) — Creates an interstitial event for the specified date.
- [`init(primaryItem:identifier:time:templateItems:restrictions:resumptionOffset:playoutLimit:userDefinedAttributes:)`](init(primaryitem_identifier_time_templateitems_restrictions_resumptionoffset_playoutlimit_userdefinedattributes_)~56d2c4.md) — Creates an interstitial event, with user-defined attributes, for the specified time.
