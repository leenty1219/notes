---
title: "AVCaptureViewControlsStyle"
path: /documentation/avkit/avcaptureviewcontrolsstyle
url: https://developer.apple.com/documentation/avkit/avcaptureviewcontrolsstyle
kind: enum
module: AVKit
platforms: "macOS 10.10+"
---

# AVCaptureViewControlsStyle

*Enumeration*

Constants that describe the capture view’s supported controls styles.

**Availability:** macOS 10.10+

```swift
enum AVCaptureViewControlsStyle
```

## Topics

### Creating a controls style

- [`init(rawValue:)`](avcaptureviewcontrolsstyle/init(rawvalue_)~856649.md)

### Controls styles

- [`AVCaptureViewControlsStyle.inline`](avcaptureviewcontrolsstyle/inline.md) — The view’s inline controls style.
- [`AVCaptureViewControlsStyle.floating`](avcaptureviewcontrolsstyle/floating.md) — The view’s floating controls style, which matches the user interface of QuickTime Player.
- [`AVCaptureViewControlsStyle.inlineDeviceSelection`](avcaptureviewcontrolsstyle/inlinedeviceselection.md) — The view’s inline device selection style.
- [`default`](avcaptureviewcontrolsstyle/default.md) — The view’s default controls style.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Customizing the view

- [`controlsStyle`](avcaptureview/controlsstyle.md) — The style of the capture controls presented by the view.
- [`videoGravity`](avcaptureview/videogravity.md) — A string value that defines how the capture view displays video within its bounds.
