---
title: "finish(with:)"
path: /documentation/avfoundation/avasynchronousciimagefilteringrequest/finish(with:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousciimagefilteringrequest/finish(with:)
kind: method
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# finish(with:)

*Instance Method*

Notifies AVFoundation that you cannot fulfill the image filtering request.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func finish(with error: any Error)
```

## Parameters

- `error`: An error object describing the reason to

## Discussion

Call this method if you cannot process the input image and wish to abort playback as a result—for example, if the [`outputImage`](../../coreimage/cifilter-swift.class/outputimage.md) object from your filter chain is nil. (If instead you want to fall back to rendering an unfiltered image, call the [`finish(with:context:)`](finish(with_context_)~07d9e0.md) and pass the [`sourceImage`](sourceimage.md) object to the `filteredImage` parameter.)

Calling this method causes AVFoundation to post a notification named [`failedToPlayToEndTimeNotification`](../avplayeritem/failedtoplaytoendtimenotification.md). Observers of this notification can use the [`AVPlayerItemFailedToPlayToEndTimeErrorKey`](../avplayeritemfailedtoplaytoendtimeerrorkey.md) key to examine the error you provide.

## See Also

### Returning the filtered image

- [`finish(with:context:)`](finish(with_context_)~07d9e0.md) — Provides the filtered video frame image to AVFoundation for further processing or display. *(deprecated)*
