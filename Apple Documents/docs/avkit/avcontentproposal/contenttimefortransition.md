---
title: "contentTimeForTransition"
path: /documentation/avkit/avcontentproposal/contenttimefortransition
url: https://developer.apple.com/documentation/avkit/avcontentproposal/contenttimefortransition
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# contentTimeForTransition

*Instance Property*

The time within the timeline of the current player item when the content proposal presentation should begin.

**Availability:** tvOS 10.0+

```swift
var contentTimeForTransition: CMTime { get }
```

## Discussion

The time value commonly marks the beginning of the end credits in a television show or movie. For other content, this may be at the very end of the video. The default value, [`indefinite`](../../coremedia/cmtime/indefinite.md), indicates that the transition should occur at the very end of the current player item’s end time; this is equivalent to using the duration of the asset.

## See Also

### Configuring the content proposal

- [`title`](title.md) — The title of the proposed content.
- [`previewImage`](previewimage.md) — The preview image of the proposed item.
- [`metadata`](metadata.md) — Optional custom metadata associated with the proposed item.
- [`automaticAcceptanceInterval`](automaticacceptanceinterval.md) — The interval between the time playback ends and automatic acceptance of this content proposal.
- [`url`](url.md) — The URL of the proposed content.
