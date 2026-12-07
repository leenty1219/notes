---
title: "AutomaticHoverEffect"
path: /documentation/swiftui/automatichovereffect
url: https://developer.apple.com/documentation/swiftui/automatichovereffect
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 2.0+"
---

# AutomaticHoverEffect

*Structure*

The default hover effect based on the surrounding context.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 2.0+

```swift
struct AutomaticHoverEffect
```

## Overview

The automatic effect will resolve to any [`defaultHoverEffect(_:)`](view/defaulthovereffect(__)~b99167.md) applied to the current View hierarchy, or a system-defined effect if no default effect has been defined.

You can also use [`automatic`](customhovereffect/automatic.md) to construct this hover effect.

## Topics

### Initializers

- [`init()`](automatichovereffect/init().md) — Creates an automatic hover effect.

## Relationships

### Conforms To

- [`CustomHoverEffect`](customhovereffect.md) — A type that represents how a view should change when a pointer hovers over a view, or when someone looks at the view.

## See Also

### Supporting types

- [`EmptyHoverEffect`](emptyhovereffect.md) — A base hover effect used to build additional effects.
- [`HighlightHoverEffect`](highlighthovereffect.md) — A hover effect that highlights views using a light source to indicate position.
- [`LiftHoverEffect`](lifthovereffect.md) — A hover effect that slides the pointer under the view and disappears as the view scales up and gains a shadow.
