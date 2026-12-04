---
title: "rename"
path: /documentation/swiftui/environmentvalues/rename
url: https://developer.apple.com/documentation/swiftui/environmentvalues/rename
kind: property
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# rename

*Instance Property*

An action that activates the standard rename interaction.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var rename: RenameAction? { get }
```

## Discussion

Use the [`renameAction(_:)`](../view/renameaction(__)~1fb34c.md) modifier to configure the rename action in the environment.

## See Also

### Renaming a document

- [`RenameButton`](../renamebutton.md) — A button that triggers a standard rename action.
- [`renameAction(_:)`](../view/renameaction(__)~1fb34c.md) — Sets a closure to run for the rename action.
- [`RenameAction`](../renameaction.md) — An action that activates a standard rename interaction.
