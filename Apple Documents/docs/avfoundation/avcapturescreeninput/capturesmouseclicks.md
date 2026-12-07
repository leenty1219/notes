---
title: "capturesMouseClicks"
path: /documentation/avfoundation/avcapturescreeninput/capturesmouseclicks
url: https://developer.apple.com/documentation/avfoundation/avcapturescreeninput/capturesmouseclicks
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# capturesMouseClicks

*Instance Property*

A Boolean value that specifies whether mouse clicks appear highlighted in the captured output.

**Availability:** macOS 10.7+

```swift
var capturesMouseClicks: Bool { get set }
```

## Discussion

By default, `AVCaptureScreenInput` does not highlight mouse clicks in its captured output.

If you set this property is set to [`true`](../../swift/true.md), mouse clicks are highlighted (a circle is drawn around the mouse for the duration of the click) in the captured output.

## See Also

### Capturing mouse activity

- [`capturesCursor`](capturescursor.md) — A Boolean value that specifies whether the mouse cursor appears in the captured output.
