---
title: "makeBody(configuration:)"
path: /documentation/swiftui/accessorybarbuttonstyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/accessorybarbuttonstyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "macOS 14.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view that represents the body of a button.

**Availability:** macOS 14.0+

```swift
nonisolated func makeBody(configuration: AccessoryBarButtonStyle.Configuration) -> some View

```

## Parameters

- `configuration`: The properties of the button.

## Discussion

The system calls this method for each [`Button`](../button.md) instance in a view hierarchy where this style is the current button style.
