---
title: "AVCaptionRenderer.Scene"
path: /documentation/avfoundation/avcaptionrenderer/scene
url: https://developer.apple.com/documentation/avfoundation/avcaptionrenderer/scene
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaptionRenderer.Scene

*Class*

An object that holds a time range and an associated state which indicates when the renderer draws output.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class Scene
```

## Overview

To render a scene, the object considers state like the existence of captions and regions, their temporal overlaps, and whether captions use animation effects. Your app can request time ranges where visual differences exist and use these time ranges to optimize drawing performance, like drawing once per scene. Alternatively, it can ignore scenes, and instead call [`render(in:for:)`](render(in_for_)~e4b164.md) repeatedly, but this may have additional performance impact.

## Topics

### Inspecting the scene

- [`timeRange`](scene/timerange.md) — The time range during which the system doesn’t modify the scene.
- [`hasActiveCaptions`](scene/hasactivecaptions.md) — A Boolean value that indicates whether the scene contains one or more active captions.
- [`needsPeriodicRefresh`](scene/needsperiodicrefresh.md) — A Boolean value that indicates whether the scene requires redrawing while your app progresses through the content.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining scene changes

- [`captionSceneChanges(in:)`](captionscenechanges(in_)~14bbf5.md) — Determine render time ranges within an enclosing time range to account for visual changes among captions.
