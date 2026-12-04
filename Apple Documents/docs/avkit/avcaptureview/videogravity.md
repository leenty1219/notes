---
title: "videoGravity"
path: /documentation/avkit/avcaptureview/videogravity
url: https://developer.apple.com/documentation/avkit/avcaptureview/videogravity
kind: property
module: AVKit
platforms: "macOS 10.10+"
---

# videoGravity

*Instance Property*

A string value that defines how the capture view displays video within its bounds.

**Availability:** macOS 10.10+

```swift
var videoGravity: AVLayerVideoGravity { get set }
```

## Discussion

See [`AVLayerVideoGravity`](../../avfoundation/avlayervideogravity.md) for supported values. The default value is [`resizeAspect`](../../avfoundation/avlayervideogravity/resizeaspect.md).

## See Also

### Customizing the view

- [`controlsStyle`](controlsstyle.md) — The style of the capture controls presented by the view.
- [`AVCaptureViewControlsStyle`](../avcaptureviewcontrolsstyle.md) — Constants that describe the capture view’s supported controls styles.
