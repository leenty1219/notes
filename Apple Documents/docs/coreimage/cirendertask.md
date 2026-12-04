---
title: "CIRenderTask"
path: /documentation/coreimage/cirendertask
url: https://developer.apple.com/documentation/coreimage/cirendertask
kind: class
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# CIRenderTask

*Class*

A single render task.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
class CIRenderTask
```

## Overview

A single render task issued in conjunction with [`CIRenderDestination`](cirenderdestination.md).

A `CIRenderTask` object appears in Xcode Quick Look as a graph.

## Topics

### Instance Methods

- [`waitUntilCompleted()`](cirendertask/waituntilcompleted().md) — Waits until the [`CIRenderTask`](cirendertask.md) finishes and returns.

### Instance Properties

- [`plannedPassCount`](cirendertask/plannedpasscount.md)
- [`plannedPeakMemory`](cirendertask/plannedpeakmemory.md)
- [`plannedPixelsOverdrawn`](cirendertask/plannedpixelsoverdrawn.md)
- [`plannedPixelsProcessed`](cirendertask/plannedpixelsprocessed.md)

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

## See Also

### Custom Render Destination

- [Generating an animation with a Core Image Render Destination](generating-an-animation-with-a-core-image-render-destination.md) — Animate a filtered image to a Metal view in a SwiftUI app using a Core Image Render Destination.
- [`CIRenderDestination`](cirenderdestination.md) — A specification for configuring all attributes of a render task’s destination and issuing asynchronous render tasks.
- [`CIRenderInfo`](cirenderinfo.md) — An encapsulation of a render task’s timing, passes, and pixels processed.
- [`CIRenderDestinationAlphaMode`](cirenderdestinationalphamode.md) — Different ways of representing alpha.
