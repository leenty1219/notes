---
title: "init(uiColor:)"
path: /documentation/swiftui/color/init(uicolor:)
url: https://developer.apple.com/documentation/swiftui/color/init(uicolor:)
kind: init
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(uiColor:)

*Initializer*

Creates a color from a UIKit color.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(uiColor: UIColor)
```

## Parameters

- `uiColor`: A [`UIColor`](../../uikit/uicolor.md) instance from which to create a color.

## Discussion

Use this method to create a SwiftUI color from a [`UIColor`](../../uikit/uicolor.md) instance. The new color preserves the adaptability of the original. For example, you can create a rectangle using [`link`](../../uikit/uicolor/link.md) to see how the shade adjusts to match the user’s system settings:

```swift
struct Box: View {
    var body: some View {
        Color(uiColor: .link)
            .frame(width: 200, height: 100)
    }
}
```

The `Box` view defined above automatically changes its appearance when the user turns on Dark Mode. With the light and dark appearances placed side by side, you can see the subtle difference in shades:

![A side by side comparison of light and dark appearance screenshots of](https://developer.apple.com/images/com.apple.SwiftUI/Color-init-3@2x.png)

> **Note**
>
> Use this initializer only if you need to convert an existing [`UIColor`](../../uikit/uicolor.md) to a SwiftUI color. Otherwise, create a SwiftUI [`Color`](../color.md) using an initializer like [`init(_:red:green:blue:opacity:)`](init(__red_green_blue_opacity_)~21eb01.md), or use a system color like [`blue`](../shapestyle/blue.md).

## See Also

### Creating a color from another color

- [`init(nsColor:)`](init(nscolor_)~ee6b25.md) — Creates a color from an AppKit color.
- [`init(cgColor:)`](init(cgcolor_)~b0d567.md) — Creates a color from a Core Graphics color.
- [`cgColor`](cgcolor.md) — A Core Graphics representation of the color, if available. *(deprecated)*
