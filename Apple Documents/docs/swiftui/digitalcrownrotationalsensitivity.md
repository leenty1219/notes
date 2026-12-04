---
title: "DigitalCrownRotationalSensitivity"
path: /documentation/swiftui/digitalcrownrotationalsensitivity
url: https://developer.apple.com/documentation/swiftui/digitalcrownrotationalsensitivity
kind: enum
module: SwiftUI
platforms: "watchOS 6.0+"
---

# DigitalCrownRotationalSensitivity

*Enumeration*

The amount of Digital Crown rotation needed to move between two integer numbers.

**Availability:** watchOS 6.0+

```swift
enum DigitalCrownRotationalSensitivity
```

## Overview

You may need to experiment to find the level of sensitivity that works for your use case.

## Topics

### Getting sensitivity options

- [`DigitalCrownRotationalSensitivity.low`](digitalcrownrotationalsensitivity/low.md) — Low sensitivity.
- [`DigitalCrownRotationalSensitivity.medium`](digitalcrownrotationalsensitivity/medium.md) — Medium sensitivity.
- [`DigitalCrownRotationalSensitivity.high`](digitalcrownrotationalsensitivity/high.md) — High sensitivity.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Interacting with the Digital Crown

- [`digitalCrownAccessory(_:)`](view/digitalcrownaccessory(__)~3bc2a6.md) — Specifies the visibility of Digital Crown accessory Views on Apple Watch.
- [`digitalCrownAccessory(content:)`](view/digitalcrownaccessory(content_)~e27306.md) — Places an accessory View next to the Digital Crown on Apple Watch.
- [`digitalCrownRotation(_:from:through:sensitivity:isContinuous:isHapticFeedbackEnabled:onChange:onIdle:)`](view/digitalcrownrotation(__from_through_sensitivity_iscontinuous_ishapticfeedbackenabled_onchange_onidle_)~3e9c31.md) — Tracks Digital Crown rotations by updating the specified binding.
- [`digitalCrownRotation(_:onChange:onIdle:)`](view/digitalcrownrotation(__onchange_onidle_)~f3771a.md) — Tracks Digital Crown rotations by updating the specified binding.
- [`digitalCrownRotation(detent:from:through:by:sensitivity:isContinuous:isHapticFeedbackEnabled:onChange:onIdle:)`](view/digitalcrownrotation(detent_from_through_by_sensitivity_iscontinuous_ishapticfeedbackenabled_onchange_onidle_)~d5e6fa.md) — Tracks Digital Crown rotations by updating the specified binding.
- [`digitalCrownRotation(_:)`](view/digitalcrownrotation(__)~3a700e.md) — Tracks Digital Crown rotations by updating the specified binding.
- [`digitalCrownRotation(_:from:through:by:sensitivity:isContinuous:isHapticFeedbackEnabled:)`](view/digitalcrownrotation(__from_through_by_sensitivity_iscontinuous_ishapticfeedbackenabled_)~31b133.md) — Tracks Digital Crown rotations by updating the specified binding.
- [`DigitalCrownEvent`](digitalcrownevent.md) — An event emitted when the user rotates the Digital Crown.
