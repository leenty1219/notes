---
title: "AuthorizationFlags"
path: /documentation/security/authorizationflags
url: https://developer.apple.com/documentation/security/authorizationflags
kind: struct
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# AuthorizationFlags

*Structure*

The flags used to specify authorization options.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct AuthorizationFlags
```

## Overview

These flags instruct the Security Server how to proceed with the function in which you pass them. You bitwise `OR` them together to specify more than one at a time. Set all unused bits to `0` to allow for future expansion.

Use these flags in calls to the [`AuthorizationCreate(_:_:_:_:)`](authorizationcreate(________)~b0fbce.md), [`AuthorizationFree(_:_:)`](authorizationfree(____)~2c3fa0.md), [`AuthorizationCopyRights(_:_:_:_:_:)`](authorizationcopyrights(__________)~bc6f10.md), and [`AuthorizationCopyRightsAsync(_:_:_:_:_:)`](authorizationcopyrightsasync(__________)~67eb1c.md) functions.

## Topics

### Initializers

- [`init(rawValue:)`](authorizationflags/init(rawvalue_)~856649.md) — Initializes an authorization flags structure.

### Type Properties

- [`interactionAllowed`](authorizationflags/interactionallowed.md) — A flag that permits user interaction as needed.
- [`extendRights`](authorizationflags/extendrights.md) — A flag that permits the Security Server to attempt to grant the rights requested.
- [`partialRights`](authorizationflags/partialrights.md) — A flag that permits the Security Server to grant rights on an individual basis.
- [`destroyRights`](authorizationflags/destroyrights.md) — A flag that instructs the Security Server to revoke authorization.
- [`preAuthorize`](authorizationflags/preauthorize.md) — A flag that instructs the Security Server to preauthorize the rights requested.
- [`noData`](authorizationflags/nodata.md) — Private flag. Do not use.
- [`skipInternalAuth`](authorizationflags/skipinternalauth.md)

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
