---
title: "ASUserDetectionStatus"
path: /documentation/authenticationservices/asuserdetectionstatus
url: https://developer.apple.com/documentation/authenticationservices/asuserdetectionstatus
kind: enum
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASUserDetectionStatus

*Enumeration*

Possible values for the real user indicator.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum ASUserDetectionStatus
```

## Topics

### User Status

- [`ASUserDetectionStatus.likelyReal`](asuserdetectionstatus/likelyreal.md) — The user appears to be a real person.
- [`ASUserDetectionStatus.unknown`](asuserdetectionstatus/unknown.md) — The system hasn’t determined whether the user might be a real person.
- [`ASUserDetectionStatus.unsupported`](asuserdetectionstatus/unsupported.md) — The system can’t determine this user’s status as a real person.

### Initializers

- [`init(rawValue:)`](asuserdetectionstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Detecting User Characteristics

- [`realUserStatus`](asauthorizationappleidcredential/realuserstatus.md) — A value that indicates whether the user appears to be a real person.
