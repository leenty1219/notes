---
title: "CompositorContentBuilder.Content"
path: /documentation/swiftui/compositorcontentbuilder/content
url: https://developer.apple.com/documentation/swiftui/compositorcontentbuilder/content
kind: struct
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# CompositorContentBuilder.Content

*Structure*

A representation of the content of a compositor content builder.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
struct Content<C> where C : CompositorContent
```

## Relationships

### Conforms To

- [`CompositorContent`](../compositorcontent.md) — A type that describes content a scene renders directly with Metal, rather than composing from SwiftUI views.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ImmersiveSpaceContent`](../immersivespacecontent.md) — A type that you can use as the content of an immersive space.
