---
title: "init()"
path: /documentation/swiftui/checkboxtogglestyle/init()
url: https://developer.apple.com/documentation/swiftui/checkboxtogglestyle/init()
kind: init
module: SwiftUI
platforms: "macOS 10.15+"
---

# init()

*Initializer*

Creates a checkbox toggle style.

**Availability:** macOS 10.15+

```swift
nonisolated init()
```

## Discussion

Don’t call this initializer directly. Instead, use the [`checkbox`](../togglestyle/checkbox.md) static variable to create this style:

```swift
Toggle("Close windows when quitting an app", isOn: $doesClose)
    .toggleStyle(.checkbox)
```
