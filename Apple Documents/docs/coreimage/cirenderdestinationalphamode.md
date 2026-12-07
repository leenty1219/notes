---
title: "CIRenderDestinationAlphaMode"
path: /documentation/coreimage/cirenderdestinationalphamode
url: https://developer.apple.com/documentation/coreimage/cirenderdestinationalphamode
kind: enum
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIRenderDestinationAlphaMode

*Enumeration*

Different ways of representing alpha.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum CIRenderDestinationAlphaMode
```

## Topics

### Enumeration Cases

- [`CIRenderDestinationAlphaMode.none`](cirenderdestinationalphamode/none.md) — Designates a destination with no alpha compositing.
- [`CIRenderDestinationAlphaMode.premultiplied`](cirenderdestinationalphamode/premultiplied.md) — Designates a destination that expects premultiplied alpha values.
- [`CIRenderDestinationAlphaMode.unpremultiplied`](cirenderdestinationalphamode/unpremultiplied.md) — Designates a destination that expects non-premultiplied alpha values.

### Initializers

- [`init(rawValue:)`](cirenderdestinationalphamode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Custom Render Destination

- [Generating an animation with a Core Image Render Destination](generating-an-animation-with-a-core-image-render-destination.md) — Animate a filtered image to a Metal view in a SwiftUI app using a Core Image Render Destination.
- [`CIRenderDestination`](cirenderdestination.md) — A specification for configuring all attributes of a render task’s destination and issuing asynchronous render tasks.
- [`CIRenderInfo`](cirenderinfo.md) — An encapsulation of a render task’s timing, passes, and pixels processed.
- [`CIRenderTask`](cirendertask.md) — A single render task.
