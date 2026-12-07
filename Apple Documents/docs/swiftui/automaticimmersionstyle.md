---
title: "AutomaticImmersionStyle"
path: /documentation/swiftui/automaticimmersionstyle
url: https://developer.apple.com/documentation/swiftui/automaticimmersionstyle
kind: struct
module: SwiftUI
platforms: "macOS 26.0+, visionOS 1.0+"
---

# AutomaticImmersionStyle

*Structure*

The default style of immersive spaces.

**Availability:** macOS 26.0+, visionOS 1.0+

```swift
struct AutomaticImmersionStyle
```

## Overview

You don’t typically use this style explicitly, but if you need to, use [`automatic`](immersionstyle/automatic.md) with the [`immersionStyle(selection:in:)`](scene/immersionstyle(selection_in_)~4944f5.md)modifier to specify this style.

## Topics

### Creating the immersion style

- [`init()`](automaticimmersionstyle/init().md)

## Relationships

### Conforms To

- [`ImmersionStyle`](immersionstyle.md) — The styles that an immersive space can have.

## See Also

### Supporting types

- [`FullImmersionStyle`](fullimmersionstyle.md) — An immersion style that displays unbounded content that completely replaces passthrough video.
- [`MixedImmersionStyle`](mixedimmersionstyle.md) — An immersion style that displays unbounded content intermixed with other app content, along with passthrough video.
- [`ProgressiveImmersionStyle`](progressiveimmersionstyle.md) — An immersion style that displays unbounded content that partially replaces passthrough video.
