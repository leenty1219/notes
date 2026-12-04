---
title: "resolveHDR(in:)"
path: /documentation/swiftui/color/resolvehdr(in:)
url: https://developer.apple.com/documentation/swiftui/color/resolvehdr(in:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# resolveHDR(in:)

*Instance Method*

Evaluates this color to a resolved color with content headroom, given a set of environment values.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func resolveHDR(in environment: EnvironmentValues) -> Color.ResolvedHDR
```

## Parameters

- `environment`: The environment of the view displaying the color.

## Return Value

The color’s value in the sRGB color space.

## See Also

### Working with high dynamic range (HDR) colors

- [`Color.ResolvedHDR`](resolvedhdr.md) — A concrete color value, including HDR headroom information.
