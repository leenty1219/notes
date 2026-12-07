---
title: "itemProviders(for:)"
path: /documentation/swiftui/dropinfo/itemproviders(for:)
url: https://developer.apple.com/documentation/swiftui/dropinfo/itemproviders(for:)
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
