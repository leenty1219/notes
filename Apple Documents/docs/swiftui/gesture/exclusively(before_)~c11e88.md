---
title: "exclusively(before:)"
path: /documentation/swiftui/gesture/exclusively(before:)
url: https://developer.apple.com/documentation/swiftui/gesture/exclusively(before:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# exclusively(before:)

*Instance Method*

Combines two gestures exclusively to create a new gesture where only one gesture succeeds, giving precedence to the first gesture.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated func exclusively<Other>(before other: Other) -> ExclusiveGesture<Self, Other> where Other : Gesture
```

## Parameters

- `other`: A gesture you combine with your gesture, to create a new, combined gesture.

## Return Value

A gesture that’s the result of combining two gestures where only one of them can succeed. SwiftUI gives precedence to the first gesture.

## See Also

### Composing gestures

- [`simultaneously(with:)`](simultaneously(with_)~e2ac0e.md) — Combines a gesture with another gesture to create a new gesture that recognizes both gestures at the same time.
- [`sequenced(before:)`](sequenced(before_)~483c55.md) — Sequences a gesture with another one to create a new gesture, which results in the second gesture only receiving events after the first gesture succeeds.
