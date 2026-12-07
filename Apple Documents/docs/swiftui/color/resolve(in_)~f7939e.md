---
title: "resolve(in:)"
path: /documentation/swiftui/color/resolve(in:)
url: https://developer.apple.com/documentation/swiftui/color/resolve(in:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# resolve(in:)

*Instance Method*

Evaluates this color to a resolved color given the current `context`.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func resolve(in environment: EnvironmentValues) -> Color.Resolved
```

## See Also

### Creating a color

- [`init(_:bundle:)`](init(__bundle_)~aaf62a.md) — Creates a color from a color set that you indicate by name.
- [`init(_:)`](init(__)~00a2b9.md) — Creates a constant color with the values specified by the resolved color.
