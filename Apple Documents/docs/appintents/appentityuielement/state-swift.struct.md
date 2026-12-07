---
title: "AppEntityUIElement.State"
path: /documentation/appintents/appentityuielement/state-swift.struct
url: https://developer.apple.com/documentation/appintents/appentityuielement/state-swift.struct
kind: struct
module: App Intents
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+"
---

# AppEntityUIElement.State

*Structure*

The current UI state of the entity that’s visible onscreen.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+

```swift
struct State
```

## Topics

### Initializers

- [`init(isSelected:)`](state-swift.struct/init(isselected_)~20ca7c.md) — Creates the state that describes if a UI element is selected.

### Instance Properties

- [`isSelected`](state-swift.struct/isselected.md) — A Boolean value that indicates whether the UI element is selected.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
