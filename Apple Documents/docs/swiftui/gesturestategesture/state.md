---
title: "state"
path: /documentation/swiftui/gesturestategesture/state
url: https://developer.apple.com/documentation/swiftui/gesturestategesture/state
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# state

*Instance Property*

A value that changes as the user performs the gesture.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var state: GestureState<State>
```

## See Also

### Creating an in-progress gesture

- [`init(base:state:body:)`](init(base_state_body_)~62036d.md) — Creates a new gesture that’s the result of an ongoing gesture.
- [`base`](base.md) — The originating gesture.
