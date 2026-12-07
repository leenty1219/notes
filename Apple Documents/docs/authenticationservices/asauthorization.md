---
title: "ASAuthorization"
path: /documentation/authenticationservices/asauthorization
url: https://developer.apple.com/documentation/authenticationservices/asauthorization
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorization

*Class*

The encapsulation of a successful authorization by a controller.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class ASAuthorization
```

## Topics

### Getting the Provider

- [`provider`](asauthorization/provider.md) — The provider that created the request that resulted in the successful authorization.

### Getting the Credential

- [`credential`](asauthorization/credential.md) — Information provided about a user after successful authentication.
- [`ASAuthorizationCredential`](asauthorizationcredential.md) — An interface that all credentials share.

### Characterizing an Authorization

- [`ASAuthorization.Scope`](asauthorization/scope.md) — The kinds of contact information that can be requested from the user.
- [`ASAuthorization.OpenIDOperation`](asauthorization/openidoperation.md) — The kinds of operations that you can perform with OpenID authentication.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling Successful Authorization

- [`authorizationController(_:didCompleteWithCustomMethod:)`](asauthorizationcontrollerdelegate/authorizationcontroller(__didcompletewithcustommethod_)~be5e8d.md) — Informs the delegate when authorization completes, and specifies the custom method the user selected.
- [`authorizationController(controller:didCompleteWithAuthorization:)`](asauthorizationcontrollerdelegate/authorizationcontroller(controller_didcompletewithauthorization_)~dc018c.md) — Tells the delegate when authorization completes successfully.
