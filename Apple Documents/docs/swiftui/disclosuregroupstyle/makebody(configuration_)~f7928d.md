---
title: "makeBody(configuration:)"
path: /documentation/swiftui/disclosuregroupstyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/disclosuregroupstyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view that represents the body of a disclosure group.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
@ContentBuilder @MainActor @preconcurrency func makeBody(configuration: Self.Configuration) -> Self.Body
```

## Parameters

- `configuration`: The properties of the instance being created.

## Discussion

SwiftUI calls this method for each instance of [`DisclosureGroup`](../disclosuregroup.md) that you create within a view hierarchy where this style is the current [`DisclosureGroupStyle`](../disclosuregroupstyle.md).

## See Also

### Creating custom disclosure group styles

- [`DisclosureGroupStyleConfiguration`](../disclosuregroupstyleconfiguration.md) — The properties of a disclosure group instance.
- [`DisclosureGroupStyle.Configuration`](configuration.md) — The properties of a disclosure group instance.
- [`Body`](body.md) — A view that represents the body of a disclosure group.
