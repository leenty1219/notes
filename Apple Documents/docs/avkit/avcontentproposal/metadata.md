---
title: "metadata"
path: /documentation/avkit/avcontentproposal/metadata
url: https://developer.apple.com/documentation/avkit/avcontentproposal/metadata
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# metadata

*Instance Property*

Optional custom metadata associated with the proposed item.

**Availability:** tvOS 10.0+

```swift
var metadata: [AVMetadataItem] { get set }
```

## Discussion

In addition to the title and preview image, you can associate any custom metadata you need for the presentation of this content proposal.

## See Also

### Configuring the content proposal

- [`contentTimeForTransition`](contenttimefortransition.md) — The time within the timeline of the current player item when the content proposal presentation should begin.
- [`title`](title.md) — The title of the proposed content.
- [`previewImage`](previewimage.md) — The preview image of the proposed item.
- [`automaticAcceptanceInterval`](automaticacceptanceinterval.md) — The interval between the time playback ends and automatic acceptance of this content proposal.
- [`url`](url.md) — The URL of the proposed content.
