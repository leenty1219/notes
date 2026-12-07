---
title: "modifier(active:identity:)"
path: /documentation/swiftui/anytransition/modifier(active:identity:)
url: https://developer.apple.com/documentation/swiftui/anytransition/modifier(active:identity:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# modifier(active:identity:)

*Type Method*

Returns a transition defined between an active modifier and an identity modifier.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func modifier<E>(active: E, identity: E) -> AnyTransition where E : ViewModifier
```

## See Also

### Creating a custom transition

- [`init(_:)`](init(__)~00a2b9.md) — Create an instance that type-erases `transition`.
