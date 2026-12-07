---
title: "itemProviders(for:)"
path: /documentation/swiftui/dropinfo/itemproviders(for:)-b6fo
url: https://developer.apple.com/documentation/swiftui/dropinfo/itemproviders(for:)-b6fo
kind: method
module: SwiftUI
platforms: "iOS 13.4+ (deprecated 27.2), iPadOS 13.4+ (deprecated 27.2), Mac Catalyst 13.4+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# itemProviders(for:)

*Instance Method*

Returns an array of items that each conform to at least one of the specified uniform type identifiers.

**Availability:** iOS 13.4+ (deprecated 27.2), iPadOS 13.4+ (deprecated 27.2), Mac Catalyst 13.4+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func itemProviders(for types: [String]) -> [NSItemProvider]
```

## Discussion

This function is only valid during the `performDrop()` action.

## See Also

### Deprecated symbols

- [`hasItemsConforming(to:)`](hasitemsconforming(to_)-4qeez~c07607.md) — Returns whether at least one item conforms to at least one of the specified uniform type identifiers. *(deprecated)*
