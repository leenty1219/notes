---
title: "onWorldRecenter(action:)"
path: /documentation/swiftui/compositorcontent/onworldrecenter(action:)
url: https://developer.apple.com/documentation/swiftui/compositorcontent/onworldrecenter(action:)
kind: method
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# onWorldRecenter(action:)

*Instance Method*

Adds an action to perform when recentering the view with the digital crown.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
nonisolated func onWorldRecenter(action: @escaping @MainActor () -> Void) -> some CompositorContent

```

## Parameters

- `action`: A closure to run when the content is recentered. This will run when the app has been recentered and is about to fade back in, equivalent to `WorldRecenterPhase.ended`.

## Discussion

When the user recenters their content, the app will fade out and then be repositioned. Once it has been repositioned, the action will be called and the app will fade back in. The action will be called if the app is not backgrounded or suspended.
