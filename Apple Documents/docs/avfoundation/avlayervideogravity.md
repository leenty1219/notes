---
title: "AVLayerVideoGravity"
path: /documentation/avfoundation/avlayervideogravity
url: https://developer.apple.com/documentation/avfoundation/avlayervideogravity
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVLayerVideoGravity

*Structure*

A structure that defines how a layer displays a player’s visual content within the layer’s bounds.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVLayerVideoGravity
```

## Topics

### Video gravities

- [`resize`](avlayervideogravity/resize.md) — The video stretches to fill the layer’s bounds.
- [`resizeAspect`](avlayervideogravity/resizeaspect.md) — The video preserves its aspect ratio and fits it within the layer’s bounds.
- [`resizeAspectFill`](avlayervideogravity/resizeaspectfill.md) — The video preserves its aspect ratio and fills the layer’s bounds.

### Initializers

- [`init(rawValue:)`](avlayervideogravity/init(rawvalue_)~856649.md) — Creates a video gravity with a string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the presentation

- [`videoRect`](avplayerlayer/videorect.md) — The current size and position of the video image that displays within the layer’s bounds.
- [`videoGravity`](avplayerlayer/videogravity.md) — A value that specifies how the layer displays the player’s visual content within the layer’s bounds.
