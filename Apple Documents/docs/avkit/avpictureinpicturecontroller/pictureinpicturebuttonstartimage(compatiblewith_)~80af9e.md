---
title: "pictureInPictureButtonStartImage(compatibleWith:)"
path: /documentation/avkit/avpictureinpicturecontroller/pictureinpicturebuttonstartimage(compatiblewith:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/pictureinpicturebuttonstartimage(compatiblewith:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+"
---

# pictureInPictureButtonStartImage(compatibleWith:)

*Type Method*

Returns a system-default template image that’s compatible with a trait collection for the button that starts Picture in Picture in your app.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+

```swift
class func pictureInPictureButtonStartImage(compatibleWith traitCollection: UITraitCollection?) -> UIImage
```

## Parameters

- `traitCollection`: A trait collection that describes the image to retrieve. Pass `nil` to use traits that describe the main screen.

## Return Value

A system-default template image.

## See Also

### Retrieving Picture in Picture template images

- [`pictureInPictureButtonStartImage`](pictureinpicturebuttonstartimage.md) — A system-default template image for the button that starts Picture in Picture in your app.
- [`pictureInPictureButtonStopImage`](pictureinpicturebuttonstopimage.md) — A system-default template image for the button that stops Picture in Picture in your app.
- [`pictureInPictureButtonStopImage(compatibleWith:)`](pictureinpicturebuttonstopimage(compatiblewith_)~a6b4a9.md) — Returns a system-default template image that’s compatible with a trait collection for the button that stops Picture in Picture in your app.
