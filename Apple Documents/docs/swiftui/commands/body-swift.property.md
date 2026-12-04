---
title: "body"
path: /documentation/swiftui/commands/body-swift.property
url: https://developer.apple.com/documentation/swiftui/commands/body-swift.property
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# body

*Instance Property*

The contents of the command hierarchy.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
@ContentBuilder @MainActor @preconcurrency var body: Self.Body { get }
```

## Discussion

For any commands that you create, provide a computed `body` property that defines the scene as a composition of other scenes. You can assemble a command hierarchy from built-in commands that SwiftUI provides, as well as other commands that you’ve defined.

## See Also

### Implementing commands

- [`Body`](body-swift.associatedtype.md) — The type of commands that represents the body of this command hierarchy.
