---
title: "onDisappear(perform:)"
path: /documentation/swiftui/compositorcontent/ondisappear(perform:)
url: https://developer.apple.com/documentation/swiftui/compositorcontent/ondisappear(perform:)
kind: method
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# onDisappear(perform:)

*Instance Method*

Adds an action to perform after this content disappears.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
nonisolated func onDisappear(perform action: (() -> Void)? = nil) -> some CompositorContent

```

## Parameters

- `action`: The action to perform. If `action` is `nil`, the call has no effect.

## Return Value

A CompositorContent that triggers `action` after it disappears.

## Discussion

The exact moment that SwiftUI calls this method depends on the specific content type that you apply it to, but the `action` closure doesn’t execute until the content disappears from the interface.
