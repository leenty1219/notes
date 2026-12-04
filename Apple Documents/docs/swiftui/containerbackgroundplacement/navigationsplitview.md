---
title: "navigationSplitView"
path: /documentation/swiftui/containerbackgroundplacement/navigationsplitview
url: https://developer.apple.com/documentation/swiftui/containerbackgroundplacement/navigationsplitview
kind: property
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, watchOS 11.0+"
---

# navigationSplitView

*Type Property*

A background placement behind the content of a [`NavigationSplitView`](../navigationsplitview.md).

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, watchOS 11.0+

```swift
static let navigationSplitView: ContainerBackgroundPlacement
```

## Discussion

This is visible behind columns that are made translucent using the `ContentBackgroundPlacement/navigation` placement. For expanded split views, this container background is also visible between the columns as the divider color.
