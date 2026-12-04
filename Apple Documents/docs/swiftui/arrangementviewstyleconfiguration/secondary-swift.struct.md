---
title: "ArrangementViewStyleConfiguration.Secondary"
path: /documentation/swiftui/arrangementviewstyleconfiguration/secondary-swift.struct
url: https://developer.apple.com/documentation/swiftui/arrangementviewstyleconfiguration/secondary-swift.struct
kind: struct
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+"
---

# ArrangementViewStyleConfiguration.Secondary

*Structure*

A type-erased view of the secondary content of an arrangement view.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+

```swift
@MainActor @preconcurrency struct Secondary
```

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Setting up a configuration

- [`primary`](primary-swift.property.md) — The primary view to lay out in an arrangement view.
- [`ArrangementViewStyleConfiguration.Primary`](primary-swift.struct.md) — A type-erased view of the primary content of an arrangement view.
- [`secondary`](secondary-swift.property.md) — The secondary view to lay out in an arrangement view.
