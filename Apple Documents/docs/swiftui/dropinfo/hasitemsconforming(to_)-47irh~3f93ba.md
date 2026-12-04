---
title: "hasItemsConforming(to:)"
path: /documentation/swiftui/dropinfo/hasitemsconforming(to:)-47irh
url: https://developer.apple.com/documentation/swiftui/dropinfo/hasitemsconforming(to:)-47irh
kind: method
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# hasItemsConforming(to:)

*Instance Method*

Indicates whether at least one item conforms to at least one of the specified uniform type identifiers.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func hasItemsConforming(to contentTypes: [UTType]) -> Bool
```

## Parameters

- `contentTypes`: The uniform type identifiers to query for.

## Return Value

Whether at least one item conforms to one of `contentTypes`.

## See Also

### Checking for items

- [`itemProviders(for:)`](itemproviders(for_)-93409~6833f5.md) — Finds item providers that conform to at least one of the specified uniform type identifiers.
