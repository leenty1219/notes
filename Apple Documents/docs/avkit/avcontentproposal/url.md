---
title: "url"
path: /documentation/avkit/avcontentproposal/url
url: https://developer.apple.com/documentation/avkit/avcontentproposal/url
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# url

*Instance Property*

The URL of the proposed content.

**Availability:** tvOS 10.0+

```swift
var url: URL? { get set }
```

## Discussion

Use this property value to initialize a new [`AVPlayerItem`](../../avfoundation/avplayeritem.md) to play when the user accepts the content proposal. If the value of this property is `nil`, the [`AVPlayerViewControllerDelegate`](../avplayerviewcontrollerdelegate.md) must handle the content proposal acceptance.

## See Also

### Configuring the content proposal

- [`contentTimeForTransition`](contenttimefortransition.md) — The time within the timeline of the current player item when the content proposal presentation should begin.
- [`title`](title.md) — The title of the proposed content.
- [`previewImage`](previewimage.md) — The preview image of the proposed item.
- [`metadata`](metadata.md) — Optional custom metadata associated with the proposed item.
- [`automaticAcceptanceInterval`](automaticacceptanceinterval.md) — The interval between the time playback ends and automatic acceptance of this content proposal.
