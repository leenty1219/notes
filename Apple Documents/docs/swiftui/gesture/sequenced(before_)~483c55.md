---
title: "sequenced(before:)"
path: /documentation/swiftui/gesture/sequenced(before:)
url: https://developer.apple.com/documentation/swiftui/gesture/sequenced(before:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# sequenced(before:)

*Instance Method*

Sequences a gesture with another one to create a new gesture, which results in the second gesture only receiving events after the first gesture succeeds.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @preconcurrency func sequenced<Other>(before other: Other) -> SequenceGesture<Self, Other> where Other : Gesture
```

## Parameters

- `other`: A gesture you want to combine with another gesture to create a new, sequenced gesture.

## Return Value

A gesture that’s a sequence of two gestures.

## See Also

### Composing gestures

- [`simultaneously(with:)`](simultaneously(with_)~e2ac0e.md) — Combines a gesture with another gesture to create a new gesture that recognizes both gestures at the same time.
- [`exclusively(before:)`](exclusively(before_)~c11e88.md) — Combines two gestures exclusively to create a new gesture where only one gesture succeeds, giving precedence to the first gesture.
