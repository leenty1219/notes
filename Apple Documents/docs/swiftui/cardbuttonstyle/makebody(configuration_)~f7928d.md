---
title: "makeBody(configuration:)"
path: /documentation/swiftui/cardbuttonstyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/cardbuttonstyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "tvOS 14.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view that represents the body of a button.

**Availability:** tvOS 14.0+

```swift
nonisolated func makeBody(configuration: CardButtonStyle.Configuration) -> some View

```

## Parameters

- `configuration`: The properties of the button.

## Discussion

The system calls this method for each [`Button`](../button.md) instance in a view hierarchy in which [`CardButtonStyle`](../cardbuttonstyle.md) is the current button style.
