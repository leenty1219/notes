---
title: "HKSwimmingStrokeStyle"
path: /documentation/healthkit/hkswimmingstrokestyle
url: https://developer.apple.com/documentation/healthkit/hkswimmingstrokestyle
kind: enum
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# HKSwimmingStrokeStyle

*Enumeration*

The style of stroke while swimming.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum HKSwimmingStrokeStyle
```

## Topics

### Strokes

- [`HKSwimmingStrokeStyle.backstroke`](hkswimmingstrokestyle/backstroke.md) — The user swam the backstroke.
- [`HKSwimmingStrokeStyle.breaststroke`](hkswimmingstrokestyle/breaststroke.md) — The user swam the breaststroke.
- [`HKSwimmingStrokeStyle.butterfly`](hkswimmingstrokestyle/butterfly.md) — The user swam the butterfly stroke.
- [`HKSwimmingStrokeStyle.freestyle`](hkswimmingstrokestyle/freestyle.md) — The user swam the freestyle stroke.
- [`HKSwimmingStrokeStyle.mixed`](hkswimmingstrokestyle/mixed.md) — The user swam a mixture of strokes.
- [`HKSwimmingStrokeStyle.kickboard`](hkswimmingstrokestyle/kickboard.md) — The user swam using a kickboard.
- [`HKSwimmingStrokeStyle.unknown`](hkswimmingstrokestyle/unknown.md) — The user’s stroke could not be determined.

### Initializers

- [`init(rawValue:)`](hkswimmingstrokestyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
