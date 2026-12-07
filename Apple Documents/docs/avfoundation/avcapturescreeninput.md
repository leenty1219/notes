---
title: "AVCaptureScreenInput"
path: /documentation/avfoundation/avcapturescreeninput
url: https://developer.apple.com/documentation/avfoundation/avcapturescreeninput
kind: class
module: AVFoundation
platforms: "macOS 10.7+"
---

# AVCaptureScreenInput

*Class*

A capture input for recording from a screen in macOS.

**Availability:** macOS 10.7+

```swift
class AVCaptureScreenInput
```

## Overview

> **Important**
>
>  Starting in macOS 12.3, use the [`ScreenCaptureKit`](../screencapturekit.md) framework for screen recording instead.

This class is a concrete capture input subclass that provides an interface to capture media from a screen or a portion of a screen.

Use instances of this class as input sources for [`AVCaptureSession`](avcapturesession.md) objects that provide media data from one of the screens connected to the system, represented by [`CGDirectDisplayID`](../coregraphics/cgdirectdisplayid.md).

## Topics

### Initializing a capture screen input

- [`init(displayID:)`](avcapturescreeninput/init(displayid_)~a22bb9.md) — Initializes a capture screen input that provides media data from the specified display.
- [`init()`](avcapturescreeninput/init().md) — Initializes a capture screen input that provides media data from the main screen.

### Setting video capture options

- [`minFrameDuration`](avcapturescreeninput/minframeduration.md) — The screen input’s minimum frame duration.
- [`cropRect`](avcapturescreeninput/croprect.md) — Indicates the bounding rectangle of the screen area to be captured, in pixels.
- [`scaleFactor`](avcapturescreeninput/scalefactor.md) — Indicates the factor by which video buffers captured from the screen are to be scaled.

### Capturing mouse activity

- [`capturesCursor`](avcapturescreeninput/capturescursor.md) — A Boolean value that specifies whether the mouse cursor appears in the captured output.
- [`capturesMouseClicks`](avcapturescreeninput/capturesmouseclicks.md) — A Boolean value that specifies whether mouse clicks appear highlighted in the captured output.

### Deprecated

- [`removesDuplicateFrames`](avcapturescreeninput/removesduplicateframes.md) — A Boolean value that specifies whether the capture input skips duplicate frames. *(deprecated)*

## Relationships

### Inherits From

- [`AVCaptureInput`](avcaptureinput.md) — An abstract superclass for objects that provide input data to a capture session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
