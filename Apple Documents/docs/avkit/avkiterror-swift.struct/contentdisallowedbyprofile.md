---
title: "contentDisallowedByProfile"
path: /documentation/avkit/avkiterror-swift.struct/contentdisallowedbyprofile
url: https://developer.apple.com/documentation/avkit/avkiterror-swift.struct/contentdisallowedbyprofile
kind: property
module: AVKit
platforms: "tvOS 13.0+"
---

# contentDisallowedByProfile

*Type Property*

An installed profile restricts access to this content.

**Availability:** tvOS 13.0+

```swift
static var contentDisallowedByProfile: AVKitError.Code { get }
```

## Discussion

The user can’t override this restriction by entering the passcode, but they may be able to override it in the Settings app.

## See Also

### Error codes

- [`unknown`](unknown.md) — An unknown error.
- [`contentRatingUnknown`](contentratingunknown.md) — The media content rating is missing or unrecognized.
- [`contentDisallowedByPasscode`](contentdisallowedbypasscode.md) — A restriction disallows access to this content, but the user can override the restriction by entering the device passcode.
- [`pictureInPictureStartFailed`](pictureinpicturestartfailed.md) — The system failed to start Picture in Picture.
