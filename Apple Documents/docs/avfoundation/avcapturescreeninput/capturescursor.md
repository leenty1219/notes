---
title: "capturesCursor"
path: /documentation/avfoundation/avcapturescreeninput/capturescursor
url: https://developer.apple.com/documentation/avfoundation/avcapturescreeninput/capturescursor
kind: property
module: AVFoundation
platforms: "macOS 10.8+"
---

# capturesCursor

*Instance Property*

A Boolean value that specifies whether the mouse cursor appears in the captured output.

**Availability:** macOS 10.8+

```swift
var capturesCursor: Bool { get set }
```

## Discussion

When this property is true (the default), captured video frames include the mouse pointer. If you change this property to false, the captured output contains only the windows on the screen (that is, the mouse pointer is invisible in captured video).

> **Note**
>
>  Even if you hide the mouse pointer in captured output, [`CMSampleBuffer`](../../coremedia/cmsamplebuffer.md) objects vended by the capture include metadata for the cursor position and mouse button state. See [`kCMIOSampleBufferAttachmentKey_MouseAndKeyboardModifiers`](../../coremediaio/kcmiosamplebufferattachmentkey_mouseandkeyboardmodifiers.md).

## See Also

### Capturing mouse activity

- [`capturesMouseClicks`](capturesmouseclicks.md) — A Boolean value that specifies whether mouse clicks appear highlighted in the captured output.
