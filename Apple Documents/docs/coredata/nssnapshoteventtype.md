---
title: "NSSnapshotEventType"
path: /documentation/coredata/nssnapshoteventtype
url: https://developer.apple.com/documentation/coredata/nssnapshoteventtype
kind: struct
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSSnapshotEventType

*Structure*

Constants that specify the reason the managed object may need to reinitialize its values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct NSSnapshotEventType
```

## Topics

### Event Types

- [`undoInsertion`](nssnapshoteventtype/undoinsertion.md) — Specifies a change due to undo from insertion.
- [`undoDeletion`](nssnapshoteventtype/undodeletion.md) — Specifies a change due to undo from deletion.
- [`undoUpdate`](nssnapshoteventtype/undoupdate.md) — Specifies a change due to a property-level undo.
- [`rollback`](nssnapshoteventtype/rollback.md) — Specifies a change due to the managed object context being rolled back.
- [`refresh`](nssnapshoteventtype/refresh.md) — Specifies a change due to the managed object being refreshed.
- [`mergePolicy`](nssnapshoteventtype/mergepolicy.md) — Specifies a change due to conflict resolution during a save operation.

### Initializers

- [`init(rawValue:)`](nssnapshoteventtype/init(rawvalue_)~856649.md) — Creates a snapshot event using a raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.
