---
title: "onChange(of:initial:_:)"
path: /documentation/swiftui/compositorcontent/onchange(of:initial:_:)
url: https://developer.apple.com/documentation/swiftui/compositorcontent/onchange(of:initial:_:)
kind: method
module: SwiftUI
platforms: "macOS 26.0+, visionOS 26.0+"
---

# onChange(of:initial:_:)

*Instance Method*

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
nonisolated func onChange<V>(of value: V, initial: Bool = false, _ action: @escaping () -> Void) -> some CompositorContent where V : Equatable

```
