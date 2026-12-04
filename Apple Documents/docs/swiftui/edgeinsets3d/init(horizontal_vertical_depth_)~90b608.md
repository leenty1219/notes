---
title: "init(horizontal:vertical:depth:)"
path: /documentation/swiftui/edgeinsets3d/init(horizontal:vertical:depth:)
url: https://developer.apple.com/documentation/swiftui/edgeinsets3d/init(horizontal:vertical:depth:)
kind: init
module: SwiftUI
platforms: "visionOS 1.0+"
---

# init(horizontal:vertical:depth:)

*Initializer*

Creates an `EdgeInsets3D` value with values provided for each axis.

**Availability:** visionOS 1.0+

```swift
@export(implementation) init(horizontal: CGFloat = 0, vertical: CGFloat = 0, depth: CGFloat = 0)
```

## Parameters

- `horizontal`: The insets to apply along the horizontal axis.
- `vertical`: The insets to apply along the vertical axis.
- `depth`: The insets to apply along the depth axis.

## See Also

### Creating an edge inset

- [`init(top:leading:bottom:trailing:front:back:)`](init(top_leading_bottom_trailing_front_back_)~93088e.md) — Creates an `EdgeInsets3D` value with values provided for each face.
