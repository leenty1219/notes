---
title: "onAppear(perform:)"
path: /documentation/swiftui/compositorcontent/onappear(perform:)
url: https://developer.apple.com/documentation/swiftui/compositorcontent/onappear(perform:)
kind: method
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# onAppear(perform:)

*Instance Method*

Adds an action to perform before this content appears.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
nonisolated func onAppear(perform action: (() -> Void)? = nil) -> some CompositorContent

```

## Parameters

- `action`: The action to perform. If `action` is `nil`, the call has no effect.

## Return Value

A CompositorContent that triggers `action` before it appears.

## Discussion

The exact moment that SwiftUI calls this method depends on the specific content type that you apply it to, but the `action` closure completes before the first rendered frame appears.
