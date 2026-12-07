---
title: "AVCaptionRenderer"
path: /documentation/avfoundation/avcaptionrenderer
url: https://developer.apple.com/documentation/avfoundation/avcaptionrenderer
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 26.4+, visionOS 26.4+"
---

# AVCaptionRenderer

*Class*

An object that renders captions for display at a particular time.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 26.4+, visionOS 26.4+

```swift
class AVCaptionRenderer
```

## Overview

This object renders a caption scene for a given time from a collection of captions. If there aren’t any captions to display at the specified time, the renderer draws an empty flood fill with a zero alpha or a color.

## Topics

### Configuring the renderer

- [`captions`](avcaptionrenderer/captions.md) — The captions to render.
- [`bounds`](avcaptionrenderer/bounds.md) — The drawing bounds of caption scenes.

### Determining scene changes

- [`captionSceneChanges(in:)`](avcaptionrenderer/captionscenechanges(in_)~14bbf5.md) — Determine render time ranges within an enclosing time range to account for visual changes among captions.
- [`AVCaptionRenderer.Scene`](avcaptionrenderer/scene.md) — An object that holds a time range and an associated state which indicates when the renderer draws output.

### Rendering a caption

- [`render(in:for:)`](avcaptionrenderer/render(in_for_)~e4b164.md) — Draw the captions for the time you specify.

### Initializers

- [`init()`](avcaptionrenderer/init().md)

### Type Methods

- [`captionPreview(forProfileID:extendedLanguageTag:renderSize:)`](avcaptionrenderer/captionpreview(forprofileid_extendedlanguagetag_rendersize_)~7ba709.md) — Generate a caption preview attributed string for the specified profile ID.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
