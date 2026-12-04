---
title: "pictureInPictureButtonStartImage"
path: /documentation/avkit/avpictureinpicturecontroller/pictureinpicturebuttonstartimage
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/pictureinpicturebuttonstartimage
kind: property
module: AVKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# pictureInPictureButtonStartImage

*Type Property*

A system-default template image for the button that starts Picture in Picture in your app.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
class var pictureInPictureButtonStartImage: UIImage { get }
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
class var pictureInPictureButtonStartImage: NSImage { get }
```
*Platforms: macOS*

## Mentioned in

- [Adopting Picture in Picture in a custom player](../adopting-picture-in-picture-in-a-custom-player.md)

## See Also

### Retrieving Picture in Picture template images

- [`pictureInPictureButtonStopImage`](pictureinpicturebuttonstopimage.md) — A system-default template image for the button that stops Picture in Picture in your app.
- [`pictureInPictureButtonStartImage(compatibleWith:)`](pictureinpicturebuttonstartimage(compatiblewith_)~80af9e.md) — Returns a system-default template image that’s compatible with a trait collection for the button that starts Picture in Picture in your app.
- [`pictureInPictureButtonStopImage(compatibleWith:)`](pictureinpicturebuttonstopimage(compatiblewith_)~a6b4a9.md) — Returns a system-default template image that’s compatible with a trait collection for the button that stops Picture in Picture in your app.
