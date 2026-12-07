---
title: "EditMode.inactive"
path: /documentation/swiftui/editmode/inactive
url: https://developer.apple.com/documentation/swiftui/editmode/inactive
kind: case
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, tvOS 13.0+, visionOS 1.0+"
---

# EditMode.inactive

*Case*

The user can’t edit the view content.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, tvOS 13.0+, visionOS 1.0+

```swift
case inactive
```

## Discussion

The [`isEditing`](isediting.md) property is `false` in this state.

## See Also

### Getting edit modes

- [`EditMode.active`](active.md) — The user can edit the view content.
- [`EditMode.transient`](transient.md) — The view is in a temporary edit mode.
