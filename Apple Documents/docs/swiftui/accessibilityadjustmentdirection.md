---
title: "AccessibilityAdjustmentDirection"
path: /documentation/swiftui/accessibilityadjustmentdirection
url: https://developer.apple.com/documentation/swiftui/accessibilityadjustmentdirection
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AccessibilityAdjustmentDirection

*Enumeration*

A directional indicator you use when making an accessibility adjustment.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum AccessibilityAdjustmentDirection
```

## Topics

### Getting an adjustment direction

- [`AccessibilityAdjustmentDirection.decrement`](accessibilityadjustmentdirection/decrement.md)
- [`AccessibilityAdjustmentDirection.increment`](accessibilityadjustmentdirection/increment.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Adding actions to views

- [`accessibilityAction(_:_:)`](view/accessibilityaction(____)~67ebda.md) — Adds an accessibility action to the view. Actions allow assistive technologies, such as the VoiceOver, to interact with the view by invoking the action.
- [`accessibilityActions(_:)`](view/accessibilityactions(__)~801868.md) — Adds multiple accessibility actions to the view.
- [`accessibilityAction(named:_:)`](view/accessibilityaction(named___)~ab8e58.md) — Adds an accessibility action to the view. Actions allow assistive technologies, such as the VoiceOver, to interact with the view by invoking the action.
- [`accessibilityAction(action:label:)`](view/accessibilityaction(action_label_)~890ce0.md) — Adds an accessibility action to the view. Actions allow assistive technologies, such as the VoiceOver, to interact with the view by invoking the action.
- [`accessibilityAction(intent:label:)`](view/accessibilityaction(intent_label_)~d20b7b.md) — Adds an accessibility action labeled by the contents of `label` to the view. Actions allow assistive technologies, such as the VoiceOver, to interact with the view by invoking the action. When the action is performed, the `intent` will b...
- [`accessibilityAction(_:intent:)`](view/accessibilityaction(__intent_)~d9501a.md) — Adds an accessibility action representing `actionKind` to the view. Actions allow assistive technologies, such as the VoiceOver, to interact with the view by invoking the action. When the action is performed, the `intent` will be invoked.
- [`accessibilityAction(named:intent:)`](view/accessibilityaction(named_intent_)~f31120.md) — Adds an accessibility action labeled `name` to the view. Actions allow assistive technologies, such as the VoiceOver, to interact with the view by invoking the action. When the action is performed, the `intent` will be invoked.
- [`accessibilityAdjustableAction(_:)`](view/accessibilityadjustableaction(__)~cf201f.md) — Adds an accessibility adjustable action to the view. Actions allow assistive technologies, such as the VoiceOver, to interact with the view by invoking the action.
- [`accessibilityScrollAction(_:)`](view/accessibilityscrollaction(__)~467999.md) — Adds an accessibility scroll action to the view. Actions allow assistive technologies, such as the VoiceOver, to interact with the view by invoking the action.
- [`accessibilityActions(category:_:)`](view/accessibilityactions(category___)~fad117.md) — Adds multiple accessibility actions to the view with a specific category. Actions allow assistive technologies, such as VoiceOver, to interact with the view by invoking the action and are grouped by their category. When multiple action m...
- [`AccessibilityActionKind`](accessibilityactionkind.md) — The structure that defines the kinds of available accessibility actions.
- [`AccessibilityActionCategory`](accessibilityactioncategory.md) — Designates an accessibility action category that is provided and named by the system.
