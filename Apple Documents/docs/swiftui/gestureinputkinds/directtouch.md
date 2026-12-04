---
title: "directTouch"
path: /documentation/swiftui/gestureinputkinds/directtouch
url: https://developer.apple.com/documentation/swiftui/gestureinputkinds/directtouch
kind: property
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# directTouch

*Type Property*

A person is touching content directly.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static let directTouch: GestureInputKinds
```

## Discussion

Examples:

- touching a screen directly with fingers,
- directly touching or pinching content in visionOS.

> **Note**
>
> In visionOS, you can further customize what hand motions your gesture recognizes using [`handActivationBehavior(_:)`](../gesture/handactivationbehavior(__)~83f037.md).

## See Also

### Gesture input options

- [`all`](all.md) — All possible gesture input kinds, present and future.
- [`indirectTouch`](indirecttouch.md) — A person is touching content indirectly.
- [`pencil`](pencil.md) — A person is touching content directly with an Apple Pencil, or an other supported pencil device.
- [`pointer`](pointer.md) — A person is pressing a mouse or a trackpad button while the pointer is pointing at content.
