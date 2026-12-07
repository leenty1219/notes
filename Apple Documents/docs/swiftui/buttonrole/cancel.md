---
title: "cancel"
path: /documentation/swiftui/buttonrole/cancel
url: https://developer.apple.com/documentation/swiftui/buttonrole/cancel
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# cancel

*Type Property*

A role that indicates a button that cancels an operation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let cancel: ButtonRole
```

## Discussion

Use this role for a button that cancels the current operation. Unlike confirmation, a cancel action implies progress will be lost by performing the operation.

## See Also

### Getting button roles

- [`destructive`](destructive.md) — A role that indicates a destructive button.
