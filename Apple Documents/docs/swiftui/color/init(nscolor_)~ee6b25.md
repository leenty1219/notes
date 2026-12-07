---
title: "init(nsColor:)"
path: /documentation/swiftui/color/init(nscolor:)
url: https://developer.apple.com/documentation/swiftui/color/init(nscolor:)
kind: init
module: SwiftUI
platforms: "macOS 12.0+"
---

# init(nsColor:)

*Initializer*

Creates a color from an AppKit color.

**Availability:** macOS 12.0+

```swift
nonisolated init(nsColor: NSColor)
```

## Parameters

- `nsColor`: An [`NSColor`](../../appkit/nscolor.md) instance from which to create a color.

## Discussion

Use this method to create a SwiftUI color from an [`NSColor`](../../appkit/nscolor.md) instance. The new color preserves the adaptability of the original. For example, you can create a rectangle using [`linkColor`](../../appkit/nscolor/linkcolor.md) to see how the shade adjusts to match the user’s system settings:

```swift
struct Box: View {
    var body: some View {
        Color(nsColor: .linkColor)
            .frame(width: 200, height: 100)
    }
}
```

The `Box` view defined above automatically changes its appearance when the user turns on Dark Mode. With the light and dark appearances placed side by side, you can see the subtle difference in shades:

![A side by side comparison of light and dark appearance screenshots of](https://developer.apple.com/images/com.apple.SwiftUI/Color-init-4@2x.png)

> **Note**
>
> Use this initializer only if you need to convert an existing [`NSColor`](../../appkit/nscolor.md) to a SwiftUI color. Otherwise, create a SwiftUI [`Color`](../color.md) using an initializer like [`init(_:red:green:blue:opacity:)`](init(__red_green_blue_opacity_)~21eb01.md), or use a system color like [`blue`](../shapestyle/blue.md).

## See Also

### Creating a color from another color

- [`init(uiColor:)`](init(uicolor_)~aa7453.md) — Creates a color from a UIKit color.
- [`init(cgColor:)`](init(cgcolor_)~b0d567.md) — Creates a color from a Core Graphics color.
- [`cgColor`](cgcolor.md) — A Core Graphics representation of the color, if available. *(deprecated)*
