---
title: "init(_:)"
path: /documentation/swiftui/anytransition/init(_:)
url: https://developer.apple.com/documentation/swiftui/anytransition/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(_:)

*Initializer*

Create an instance that type-erases `transition`.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init<T>(_ transition: T) where T : Transition
```

## See Also

### Creating a custom transition

- [`modifier(active:identity:)`](modifier(active_identity_)~f0ad8b.md) — Returns a transition defined between an active modifier and an identity modifier.
