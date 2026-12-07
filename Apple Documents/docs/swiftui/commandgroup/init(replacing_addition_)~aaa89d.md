---
title: "init(replacing:addition:)"
path: /documentation/swiftui/commandgroup/init(replacing:addition:)
url: https://developer.apple.com/documentation/swiftui/commandgroup/init(replacing:addition:)
kind: init
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# init(replacing:addition:)

*Initializer*

A value describing the complete replacement of the contents of the indicated group with the given views.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
nonisolated init(replacing group: CommandGroupPlacement, @ContentBuilder addition: () -> Content)
```

## See Also

### Creating a command group

- [`init(after:addition:)`](init(after_addition_)~e0f4d2.md) — A value describing the addition of the given views to the end of the indicated group.
- [`init(before:addition:)`](init(before_addition_)~d27d61.md) — A value describing the addition of the given views to the beginning of the indicated group.
