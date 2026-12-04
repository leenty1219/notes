---
title: "DefaultFocusEvaluationPriority"
path: /documentation/swiftui/defaultfocusevaluationpriority
url: https://developer.apple.com/documentation/swiftui/defaultfocusevaluationpriority
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# DefaultFocusEvaluationPriority

*Structure*

Prioritizations for default focus preferences when evaluating where to move focus in different circumstances.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct DefaultFocusEvaluationPriority
```

## Topics

### Getting the priorities

- [`automatic`](defaultfocusevaluationpriority/automatic.md) — Use the default focus preference when focus moves into the affected branch automatically, but ignore it when the movement is driven by a user-initiated navigation command.
- [`userInitiated`](defaultfocusevaluationpriority/userinitiated.md) — Always use the default focus preference when focus moves into the affected branch.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Controlling default focus

- [`prefersDefaultFocus(_:in:)`](view/prefersdefaultfocus(__in_)~02356e.md) — Indicates that the view should receive focus by default for a given namespace.
- [`defaultFocus(_:_:priority:)`](view/defaultfocus(____priority_)~dd812f.md) — Defines a region of the window in which default focus is evaluated by assigning a value to a given focus state binding.
