---
title: "AccessibilityActionCategory"
path: /documentation/swiftui/accessibilityactioncategory
url: https://developer.apple.com/documentation/swiftui/accessibilityactioncategory
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AccessibilityActionCategory

*Structure*

Designates an accessibility action category that is provided and named by the system.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct AccessibilityActionCategory
```

## Topics

### Initializers

- [`init(_:)`](accessibilityactioncategory/init(__)~00a2b9.md) — Creates a custom action category labeled by `nameResource`.

### Type Properties

- [`default`](accessibilityactioncategory/default.md) — An accessibility action category for the default actions of a view. This category replaces the system provided actions rotor for accessibility technologies like VoiceOver.
- [`edit`](accessibilityactioncategory/edit.md) — An accessibility action category for associating actions related to editing text. This category replaces the system provided Edit actions for accessibility technologies like VoiceOver.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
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
- [`AccessibilityAdjustmentDirection`](accessibilityadjustmentdirection.md) — A directional indicator you use when making an accessibility adjustment.
