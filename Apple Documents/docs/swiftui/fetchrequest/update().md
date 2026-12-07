---
title: "update()"
path: /documentation/swiftui/fetchrequest/update()
url: https://developer.apple.com/documentation/swiftui/fetchrequest/update()
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# update()

*Instance Method*

Updates the fetched results.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency mutating func update()
```

## Discussion

SwiftUI calls this function before rendering a view’s [`body`](../view/body-8kl5o.md) to ensure the view has the most recent fetched results.

## See Also

### Getting the fetched results

- [`wrappedValue`](wrappedvalue.md) — The fetched results of the fetch request.
