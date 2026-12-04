---
title: "EditMode.transient"
path: /documentation/swiftui/editmode/transient
url: https://developer.apple.com/documentation/swiftui/editmode/transient
kind: case
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, tvOS 13.0+, visionOS 1.0+"
---

# EditMode.transient

*Case*

The view is in a temporary edit mode.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, tvOS 13.0+, visionOS 1.0+

```swift
case transient
```

## Discussion

The use of this state varies by platform and for different controls. As an example, SwiftUI might engage temporary edit mode over the duration of a swipe gesture.

The [`isEditing`](isediting.md) property is `true` in this state.

## See Also

### Getting edit modes

- [`EditMode.active`](active.md) — The user can edit the view content.
- [`EditMode.inactive`](inactive.md) — The user can’t edit the view content.
