---
title: "CrossFadeNavigationTransition"
path: /documentation/swiftui/crossfadenavigationtransition
url: https://developer.apple.com/documentation/swiftui/crossfadenavigationtransition
kind: struct
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CrossFadeNavigationTransition

*Structure*

A navigation transition that cross-fades between the appearing view and the disappearing view.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct CrossFadeNavigationTransition
```

## Relationships

### Conforms To

- [`NavigationTransition`](navigationtransition.md) — A type that defines the transition to use when navigating to a view.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Defining navigation transitions

- [`navigationTransition(_:)`](view/navigationtransition(__)~049ae7.md) — Sets the navigation transition style for this view.
- [`NavigationTransition`](navigationtransition.md) — A type that defines the transition to use when navigating to a view.
- [`AnyNavigationTransition`](anynavigationtransition.md) — A type-erasing navigation transition that allows for providing any navigation transition value dynamically.
