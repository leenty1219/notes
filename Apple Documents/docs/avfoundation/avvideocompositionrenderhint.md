---
title: "AVVideoCompositionRenderHint"
path: /documentation/avfoundation/avvideocompositionrenderhint
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionrenderhint
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# AVVideoCompositionRenderHint

*Class*

Information about upcoming composition requests, such as composition start time and end time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class AVVideoCompositionRenderHint
```

## Topics

### Managing composition timing

- [`startCompositionTime`](avvideocompositionrenderhint/startcompositiontime.md) — The start time of the upcoming composition requests.
- [`endCompositionTime`](avvideocompositionrenderhint/endcompositiontime.md) — The end time of the upcoming composition requests.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Preparing to render frames

- [`anticipateRendering(using:)`](avvideocompositing/anticipaterendering(using_)~f45857.md) — Informs a custom video compositor about upcoming rendering requests.
- [`prerollForRendering(using:)`](avvideocompositing/prerollforrendering(using_)~2ae905.md) — Tells a custom video compositor to perform any work in the prerolling phase.
