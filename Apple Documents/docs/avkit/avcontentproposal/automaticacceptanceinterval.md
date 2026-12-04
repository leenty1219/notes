---
title: "automaticAcceptanceInterval"
path: /documentation/avkit/avcontentproposal/automaticacceptanceinterval
url: https://developer.apple.com/documentation/avkit/avcontentproposal/automaticacceptanceinterval
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# automaticAcceptanceInterval

*Instance Property*

The interval between the time playback ends and automatic acceptance of this content proposal.

**Availability:** tvOS 10.0+

```swift
var automaticAcceptanceInterval: TimeInterval { get set }
```

## Discussion

The content proposal displays a countdown timer to reflect this value. Set this value to [`nan`](../../swift/double/nan.md) to disable the default, which is automatic acceptance.

## See Also

### Configuring the content proposal

- [`contentTimeForTransition`](contenttimefortransition.md) — The time within the timeline of the current player item when the content proposal presentation should begin.
- [`title`](title.md) — The title of the proposed content.
- [`previewImage`](previewimage.md) — The preview image of the proposed item.
- [`metadata`](metadata.md) — Optional custom metadata associated with the proposed item.
- [`url`](url.md) — The URL of the proposed content.
