---
title: "makeBody(configuration:)"
path: /documentation/swiftui/buttonstyle/makebody(configuration:)
url: https://developer.apple.com/documentation/swiftui/buttonstyle/makebody(configuration:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# makeBody(configuration:)

*Instance Method*

Creates a view that represents the body of a button.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@ContentBuilder @MainActor @preconcurrency func makeBody(configuration: Self.Configuration) -> Self.Body
```

## Parameters

- `configuration`: The properties of the button.

## Discussion

The system calls this method for each [`Button`](../button.md) instance in a view hierarchy where this style is the current button style.

## See Also

### Custom button styles

- [`ButtonStyle.Configuration`](configuration.md) — The properties of a button.
- [`Body`](body.md) — A view that represents the body of a button.
