---
title: "CTCellularDataRestrictedState"
path: /documentation/coretelephony/ctcellulardatarestrictedstate
url: https://developer.apple.com/documentation/coretelephony/ctcellulardatarestrictedstate
kind: enum
module: Core Telephony
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.10+"
---

# CTCellularDataRestrictedState

*Enumeration*

The possible states of the cellular data policy.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.10+

```swift
enum CTCellularDataRestrictedState
```

## Topics

### Constants

- [`CTCellularDataRestrictedState.notRestricted`](ctcellulardatarestrictedstate/notrestricted.md) — A state that allows access to cellular data.
- [`CTCellularDataRestrictedState.restricted`](ctcellulardatarestrictedstate/restricted.md) — A state that denies access to cellular data.
- [`CTCellularDataRestrictedState.restrictedStateUnknown`](ctcellulardatarestrictedstate/restrictedstateunknown.md) — A state whose access to cellular data is unknown.

### Initializers

- [`init(rawValue:)`](ctcellulardatarestrictedstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining the Cellular Data Restricted State

- [`restrictedState`](ctcellulardata/restrictedstate.md) — The current state of cellular data restrictions.
