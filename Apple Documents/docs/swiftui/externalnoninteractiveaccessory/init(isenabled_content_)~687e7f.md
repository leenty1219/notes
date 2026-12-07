---
title: "init(isEnabled:content:)"
path: /documentation/swiftui/externalnoninteractiveaccessory/init(isenabled:content:)
url: https://developer.apple.com/documentation/swiftui/externalnoninteractiveaccessory/init(isenabled:content:)
kind: init
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+"
---

# init(isEnabled:content:)

*Initializer*

Creates a scene accessory that presents non-interactive content on an external display with a binding for programmatic enablement.

**Availability:** iOS 27.0+, iPadOS 27.0+

```swift
nonisolated init(isEnabled: Binding<Bool>, @ContentBuilder content: @escaping () -> Content)
```

## Parameters

- `isEnabled`: A binding for whether or not the accessory should present if available.
- `content`: The scene’s content.
