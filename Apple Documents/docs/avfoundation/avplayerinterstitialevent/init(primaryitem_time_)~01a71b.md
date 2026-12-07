---
title: "init(primaryItem:time:)"
path: /documentation/avfoundation/avplayerinterstitialevent/init(primaryitem:time:)
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/init(primaryitem:time:)
kind: init
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(primaryItem:time:)

*Initializer*

Creates an interstitial event for the specified time.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
convenience init(primaryItem: AVPlayerItem, time: CMTime)
```

## Parameters

- `primaryItem`: A player item that provides the primary playback content. It defines the timeline during which an interstitial event occurs. The item must have an asset that provides an intrinsic mapping from its timeline to real-time dates.
- `time`: A time within the timeline of the primary item at which to temporarily suspend playback of primary content, and play interstitial content instead.

## See Also

### Creating an event

- [`init(primaryItem:date:)`](init(primaryitem_date_)~0edcb8.md) — Creates an interstitial event for the specified date.
- [`init(primaryItem:identifier:time:templateItems:restrictions:resumptionOffset:playoutLimit:userDefinedAttributes:)`](init(primaryitem_identifier_time_templateitems_restrictions_resumptionoffset_playoutlimit_userdefinedattributes_)~56d2c4.md) — Creates an interstitial event, with user-defined attributes, for the specified time.
- [`init(primaryItem:identifier:date:templateItems:restrictions:resumptionOffset:playoutLimit:userDefinedAttributes:)`](init(primaryitem_identifier_date_templateitems_restrictions_resumptionoffset_playoutlimit_userdefinedattributes_)~9c7408.md) — Creates an interstitial event, with user-defined attributes, for the specified date.
