---
title: "CTCellularPlanStatusAuthorization"
path: /documentation/coretelephony/ctcellularplanstatusauthorization
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanstatusauthorization
kind: enum
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTCellularPlanStatusAuthorization

*Enumeration*

Constants that indicate the authorization status for accessing cellular plan information for a phone number.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
enum CTCellularPlanStatusAuthorization
```

## Overview

The [`requestAuthorization(forPhoneNumber:completion:)`](ctcellularplanstatus/requestauthorization(forphonenumber_completion_)~bf29b2.md) and [`getAuthorizationStatus(forPhoneNumber:completion:)`](ctcellularplanstatus/getauthorizationstatus(forphonenumber_completion_)~913d22.md) methods return a value of this type in their completion handlers.

## Topics

### Determining an authorization state

- [`CTCellularPlanStatusAuthorization.authorized`](ctcellularplanstatusauthorization/authorized.md) — A status that indicates the person granted authorization to access cellular plan status information for the phone number.
- [`CTCellularPlanStatusAuthorization.notAuthorized`](ctcellularplanstatusauthorization/notauthorized.md) — A status that indicates the person didn’t grant authorization, or explicitly denied it.
- [`CTCellularPlanStatusAuthorization.restricted`](ctcellularplanstatusauthorization/restricted.md) — A status that indicates a feature is unavailable for the given phone number.
- [`CTCellularPlanStatusAuthorization.notSupported`](ctcellularplanstatusauthorization/notsupported.md) — A status that indicates the system can’t determine authorization.

### Creating an authorization state

- [`init(rawValue:)`](ctcellularplanstatusauthorization/init(rawvalue_)~856649.md) — Initializes an authorization status.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Requesting phone number authorization

- [`requestAuthorization(forPhoneNumber:completion:)`](ctcellularplanstatus/requestauthorization(forphonenumber_completion_)~bf29b2.md) — Presents a prompt that asks the person to allow cellular plan checks for their phone number.
