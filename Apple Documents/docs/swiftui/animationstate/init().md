---
title: "init()"
path: /documentation/swiftui/animationstate/init()
url: https://developer.apple.com/documentation/swiftui/animationstate/init()
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init()

*Initializer*

Create an empty state container.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init()
```

## Discussion

You don’t typically create an instance of [`AnimationState`](../animationstate.md) directly. Instead, the [`AnimationContext`](../animationcontext.md) provides the animation state to an instance of [`CustomAnimation`](../customanimation.md).
