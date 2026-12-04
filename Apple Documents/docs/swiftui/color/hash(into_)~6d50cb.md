---
title: "hash(into:)"
path: /documentation/swiftui/color/hash(into:)
url: https://developer.apple.com/documentation/swiftui/color/hash(into:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# hash(into:)

*Instance Method*

Hashes the essential components of the color by feeding them into the given hash function.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func hash(into hasher: inout Hasher)
```

## Parameters

- `hasher`: The hash function to use when combining the components of the color.

## See Also

### Comparing colors

- [`==(_:_:)`](==(____)~01cdb1.md) — Indicates whether two colors are equal.
