---
title: "itemProviders(for:)"
path: /documentation/swiftui/dropinfo/itemproviders(for:)-93409
url: https://developer.apple.com/documentation/swiftui/dropinfo/itemproviders(for:)-93409
kind: method
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# itemProviders(for:)

*Instance Method*

Finds item providers that conform to at least one of the specified uniform type identifiers.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func itemProviders(for contentTypes: [UTType]) -> [NSItemProvider]
```

## Parameters

- `contentTypes`: The uniform type identifiers to query for.

## Return Value

The item providers that conforms to `contentTypes`.

## Discussion

This function is only valid during the `performDrop()` action.

## See Also

### Checking for items

- [`hasItemsConforming(to:)`](hasitemsconforming(to_)-47irh~3f93ba.md) — Indicates whether at least one item conforms to at least one of the specified uniform type identifiers.
