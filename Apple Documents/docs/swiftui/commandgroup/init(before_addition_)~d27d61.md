---
title: "init(before:addition:)"
path: /documentation/swiftui/commandgroup/init(before:addition:)
url: https://developer.apple.com/documentation/swiftui/commandgroup/init(before:addition:)
kind: init
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# init(before:addition:)

*Initializer*

A value describing the addition of the given views to the beginning of the indicated group.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
nonisolated init(before group: CommandGroupPlacement, @ContentBuilder addition: () -> Content)
```

## See Also

### Creating a command group

- [`init(after:addition:)`](init(after_addition_)~e0f4d2.md) — A value describing the addition of the given views to the end of the indicated group.
- [`init(replacing:addition:)`](init(replacing_addition_)~aaa89d.md) — A value describing the complete replacement of the contents of the indicated group with the given views.
