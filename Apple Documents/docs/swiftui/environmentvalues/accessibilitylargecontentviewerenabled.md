---
title: "accessibilityLargeContentViewerEnabled"
path: /documentation/swiftui/environmentvalues/accessibilitylargecontentviewerenabled
url: https://developer.apple.com/documentation/swiftui/environmentvalues/accessibilitylargecontentviewerenabled
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# accessibilityLargeContentViewerEnabled

*Instance Property*

Whether the Large Content Viewer is enabled.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var accessibilityLargeContentViewerEnabled: Bool { get }
```

## Discussion

The system can automatically provide a large content view with [`accessibilityShowsLargeContentViewer()`](../view/accessibilityshowslargecontentviewer().md) or you can provide your own with [`accessibilityShowsLargeContentViewer(_:)`](../view/accessibilityshowslargecontentviewer(__)~70acb2.md).

While it is not necessary to check this value before adding a large content view, it may be helpful if you need to adjust the behavior of a gesture. For example, a button with a long press handler might increase its long press duration so the user can read the text in the large content viewer first.

## See Also

### Enlarging content

- [`accessibilityShowsLargeContentViewer()`](../view/accessibilityshowslargecontentviewer().md) — Adds a default large content view to be shown by the large content viewer.
- [`accessibilityShowsLargeContentViewer(_:)`](../view/accessibilityshowslargecontentviewer(__)~70acb2.md) — Adds a custom large content view to be shown by the large content viewer.
