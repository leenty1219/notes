---
title: "body"
path: /documentation/swiftui/gesturestategesture/body
url: https://developer.apple.com/documentation/swiftui/gesturestategesture/body
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# body

*Instance Property*

The updating gesture containing the originating gesture’s value, the updated state of the gesture, and a transaction.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var body: (GestureStateGesture<Base, State>.Value, inout State, inout Transaction) -> Void
```
