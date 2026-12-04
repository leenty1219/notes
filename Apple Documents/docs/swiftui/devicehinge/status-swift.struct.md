---
title: "DeviceHinge.Status"
path: /documentation/swiftui/devicehinge/status-swift.struct
url: https://developer.apple.com/documentation/swiftui/devicehinge/status-swift.struct
kind: struct
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+"
---

# DeviceHinge.Status

*Structure*

The status of an individual hinge.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+

```swift
struct Status
```

## Topics

### Getting hinge status

- [`closed`](status-swift.struct/closed.md) — The hinge is closed.
- [`fullyOpen`](status-swift.struct/fullyopen.md) — The hinge is open as far as the device allows.
- [`partiallyOpen`](status-swift.struct/partiallyopen.md) — The hinge is partially open.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting hinge information

- [`angle`](angle.md) — Current angle of the hinge.
- [`status`](status-swift.property.md) — Current status of the hinge.
