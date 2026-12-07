---
title: "MTRApplicationLauncherStatus"
path: /documentation/matter/mtrapplicationlauncherstatus
url: https://developer.apple.com/documentation/matter/mtrapplicationlauncherstatus
kind: enum
module: Matter
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 16.1+, visionOS 1.0+, watchOS 9.1+"
---

# MTRApplicationLauncherStatus

*Enumeration*

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 16.1+, visionOS 1.0+, watchOS 9.1+

```swift
enum MTRApplicationLauncherStatus
```

## Topics

### Enumeration Cases

- [`MTRApplicationLauncherStatus.appNotAvailable`](mtrapplicationlauncherstatus/appnotavailable.md)
- [`MTRApplicationLauncherStatus.success`](mtrapplicationlauncherstatus/success.md)
- [`MTRApplicationLauncherStatus.systemBusy`](mtrapplicationlauncherstatus/systembusy.md)
- [`MTRApplicationLauncherStatus.downloading`](mtrapplicationlauncherstatus/downloading.md)
- [`MTRApplicationLauncherStatus.installing`](mtrapplicationlauncherstatus/installing.md)
- [`MTRApplicationLauncherStatus.pendingUserApproval`](mtrapplicationlauncherstatus/pendinguserapproval.md)

### Initializers

- [`init(rawValue:)`](mtrapplicationlauncherstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
