---
title: "FormPresentationSizing"
path: /documentation/swiftui/formpresentationsizing
url: https://developer.apple.com/documentation/swiftui/formpresentationsizing
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# FormPresentationSizing

*Structure*

The size is appropriate for forms and slightly less wide than`.page`

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct FormPresentationSizing
```

## Overview

On iOS, `.form` sizing enforces a platform-defined floor for the vertical and horizontal dimensions. On macOS, no floor is enforced, however a maximum proposed height is derived from the presenter height. To achieve presentations outside of these bounds, see `PresentationSizing.fitted` or implement your own custom [`PresentationSizing`](presentationsizing.md).

> **See Also**
>
> [`form`](presentationsizing/form.md)

## Relationships

### Conforms To

- [`PresentationSizing`](presentationsizing.md) — A type that defines the size of the presentation content and how the presentation size adjusts to its content’s size changing.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting types

- [`AutomaticPresentationSizing`](automaticpresentationsizing.md) — The default presentation sizing, appropriate for the platform.
- [`FittedPresentationSizing`](fittedpresentationsizing.md) — The size of the presentation is dictated by the ideal size of the content.
- [`PagePresentationSizing`](pagepresentationsizing.md) — The size is roughly the size of a page of paper, appropriate for informational or compositional content.
