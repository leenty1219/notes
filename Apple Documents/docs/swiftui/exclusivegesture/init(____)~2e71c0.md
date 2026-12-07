---
title: "init(_:_:)"
path: /documentation/swiftui/exclusivegesture/init(_:_:)
url: https://developer.apple.com/documentation/swiftui/exclusivegesture/init(_:_:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:_:)

*Initializer*

Creates a gesture from two gestures where only one of them succeeds.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated init(_ first: First, _ second: Second)
```

## Parameters

- `first`: The first of two gestures. This gesture has precedence over the other gesture.
- `second`: The second of two gestures.

## See Also

### Creating the gesture

- [`first`](first.md) — The first of two gestures.
- [`second`](second.md) — The second of two gestures.
