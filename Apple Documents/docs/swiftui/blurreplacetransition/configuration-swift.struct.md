---
title: "BlurReplaceTransition.Configuration"
path: /documentation/swiftui/blurreplacetransition/configuration-swift.struct
url: https://developer.apple.com/documentation/swiftui/blurreplacetransition/configuration-swift.struct
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# BlurReplaceTransition.Configuration

*Structure*

Configuration properties for a transition.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Configuration
```

## Topics

### Getting the transition configuration

- [`downUp`](configuration-swift.struct/downup.md) — A configuration that requests a transition that scales the view down while removing it and up while inserting it.
- [`upUp`](configuration-swift.struct/upup.md) — A configuration that requests a transition that scales the view up while both removing and inserting it.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating the transition

- [`init(configuration:)`](init(configuration_)~7890ba.md) — Creates a new transition.
- [`configuration`](configuration-swift.property.md) — The transition configuration.
