---
title: "init(isEnabled:content:)"
path: /documentation/swiftui/cameracaptureaccessory/init(isenabled:content:)
url: https://developer.apple.com/documentation/swiftui/cameracaptureaccessory/init(isenabled:content:)
kind: init
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+"
---

# init(isEnabled:content:)

*Initializer*

Creates a scene accessory that presents content during camera capture, with a binding for programmatic enablement.

**Availability:** iOS 27.1+, iPadOS 27.1+

```swift
nonisolated init(isEnabled: Binding<Bool>, @ContentBuilder content: @escaping () -> Content)
```

## Parameters

- `isEnabled`: A binding for whether or not the accessory should present if available.
- `content`: The scene’s content.
