---
title: "AVVideoApertureMode"
path: /documentation/avfoundation/avvideoaperturemode
url: https://developer.apple.com/documentation/avfoundation/avvideoaperturemode
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVVideoApertureMode

*Structure*

A value that describes how a video is scaled or cropped.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVVideoApertureMode
```

## Topics

### Aperture modes

- [`cleanAperture`](avvideoaperturemode/cleanaperture.md) — The pixel aspect ratio and clean aperture will be applied.
- [`encodedPixels`](avvideoaperturemode/encodedpixels.md) — The encoded dimensions of the image description are displayed.
- [`productionAperture`](avvideoaperturemode/productionaperture.md) — The pixel aspect ratio will be applied.

### Initializers

- [`init(rawValue:)`](avvideoaperturemode/init(rawvalue_)~856649.md) — Creates a video aperture mode with a string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring presentation

- [`presentationSize`](avplayeritem/presentationsize.md) — The size at which the visual portion of the item is presented by the player.
- [`preferredMaximumResolution`](avplayeritem/preferredmaximumresolution.md) — The desired maximum resolution of a video that is to be downloaded.
- [`videoApertureMode`](avplayeritem/videoaperturemode.md) — The video aperture mode to apply during playback.
