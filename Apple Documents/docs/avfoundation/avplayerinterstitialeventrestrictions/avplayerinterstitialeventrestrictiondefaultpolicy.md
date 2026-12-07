---
title: "AVPlayerInterstitialEventRestrictionDefaultPolicy"
path: /documentation/avfoundation/avplayerinterstitialeventrestrictions/avplayerinterstitialeventrestrictiondefaultpolicy
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventrestrictions/avplayerinterstitialeventrestrictiondefaultpolicy
kind: case
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AVPlayerInterstitialEventRestrictionDefaultPolicy

*Enumeration Case*

The default restriction policy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
AVPlayerInterstitialEventRestrictionDefaultPolicy
```

## Discussion

By default, an event imposes no restrictions.

## See Also

### Configure

- [`constrainsSeekingForwardInPrimaryContent`](../avplayerinterstitialevent/restrictions-swift.struct/constrainsseekingforwardinprimarycontent.md) — A restriction that indicates the event doesn’t allow seeking forward within an interstitial item.
- [`requiresPlaybackAtPreferredRateForAdvancement`](../avplayerinterstitialevent/restrictions-swift.struct/requiresplaybackatpreferredrateforadvancement.md) — A restriction that indicates the event doesn’t allow advancing the current time within an interstitial item.
- [`AVPlayerInterstitialEventRestrictionNone`](avplayerinterstitialeventrestrictionnone.md) — A value that indicates no restrictions on playback of primary or interstitial content.
