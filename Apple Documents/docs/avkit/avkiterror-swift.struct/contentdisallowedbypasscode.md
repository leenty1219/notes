---
title: "contentDisallowedByPasscode"
path: /documentation/avkit/avkiterror-swift.struct/contentdisallowedbypasscode
url: https://developer.apple.com/documentation/avkit/avkiterror-swift.struct/contentdisallowedbypasscode
kind: property
module: AVKit
platforms: "tvOS 13.0+"
---

# contentDisallowedByPasscode

*Type Property*

A restriction disallows access to this content, but the user can override the restriction by entering the device passcode.

**Availability:** tvOS 13.0+

```swift
static var contentDisallowedByPasscode: AVKitError.Code { get }
```

## See Also

### Error codes

- [`unknown`](unknown.md) — An unknown error.
- [`contentRatingUnknown`](contentratingunknown.md) — The media content rating is missing or unrecognized.
- [`contentDisallowedByProfile`](contentdisallowedbyprofile.md) — An installed profile restricts access to this content.
- [`pictureInPictureStartFailed`](pictureinpicturestartfailed.md) — The system failed to start Picture in Picture.
