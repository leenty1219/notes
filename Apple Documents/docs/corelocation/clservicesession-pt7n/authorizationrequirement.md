---
title: "CLServiceSession.AuthorizationRequirement"
path: /documentation/corelocation/clservicesession-pt7n/authorizationrequirement
url: https://developer.apple.com/documentation/corelocation/clservicesession-pt7n/authorizationrequirement
kind: enum
module: Core Location
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# CLServiceSession.AuthorizationRequirement

*Enumeration*

Values that describe when the service session needs to request authorization.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
enum AuthorizationRequirement
```

## Topics

### Authorization requirement values

- [`CLServiceSession.AuthorizationRequirement.always`](authorizationrequirement/always.md)
- [`CLServiceSession.AuthorizationRequirement.none`](authorizationrequirement/none.md)
- [`CLServiceSession.AuthorizationRequirement.whenInUse`](authorizationrequirement/wheninuse.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Creating a session

- [`init(authorization:)`](init(authorization_)~1386ac.md) — Creates a services session by using the authorization mode you specify.
- [`init(authorization:fullAccuracyPurposeKey:)`](init(authorization_fullaccuracypurposekey_)~8665f0.md) — Creates a services session by using the authorization mode and purpose key you specify.
