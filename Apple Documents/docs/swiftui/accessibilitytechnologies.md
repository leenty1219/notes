---
title: "AccessibilityTechnologies"
path: /documentation/swiftui/accessibilitytechnologies
url: https://developer.apple.com/documentation/swiftui/accessibilitytechnologies
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AccessibilityTechnologies

*Structure*

Accessibility technologies available to the system.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AccessibilityTechnologies
```

## Topics

### Getting technology types

- [`switchControl`](accessibilitytechnologies/switchcontrol.md) — The value that represents a Switch Control, allowing the use of the entire system using controller buttons, a breath-controlled switch or similar hardware.
- [`voiceOver`](accessibilitytechnologies/voiceover.md) — The value that represents the VoiceOver screen reader, allowing use of the system without seeing the screen visually.

### Creating a technology type

- [`init()`](accessibilitytechnologies/init().md) — Creates a new accessibility technologies structure with an empy accessibility technology set.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Supporting types

- [`AccessibilityAttachmentModifier`](accessibilityattachmentmodifier.md) — A view modifier that adds accessibility properties to the view
