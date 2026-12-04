---
title: "previewImage"
path: /documentation/avkit/avcontentproposal/previewimage
url: https://developer.apple.com/documentation/avkit/avcontentproposal/previewimage
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# previewImage

*Instance Property*

The preview image of the proposed item.

**Availability:** tvOS 10.0+

```swift
var previewImage: UIImage? { get }
```

## Discussion

The preview image you provide should typically be a frame from the proposed video, not the poster artwork.

## See Also

### Configuring the content proposal

- [`contentTimeForTransition`](contenttimefortransition.md) — The time within the timeline of the current player item when the content proposal presentation should begin.
- [`title`](title.md) — The title of the proposed content.
- [`metadata`](metadata.md) — Optional custom metadata associated with the proposed item.
- [`automaticAcceptanceInterval`](automaticacceptanceinterval.md) — The interval between the time playback ends and automatic acceptance of this content proposal.
- [`url`](url.md) — The URL of the proposed content.
