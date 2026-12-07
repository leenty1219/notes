---
title: "ASAuthorizationCustomMethod"
path: /documentation/authenticationservices/asauthorizationcustommethod
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcustommethod
kind: struct
module: Authentication Services
platforms: "tvOS 15.0+"
---

# ASAuthorizationCustomMethod

*Structure*

The custom authorization method.

**Availability:** tvOS 15.0+

```swift
struct ASAuthorizationCustomMethod
```

## Discussion

Use [`ASAuthorizationCustomMethod`](asauthorizationcustommethod.md) to specify a type of custom sign-in in tvOS, like enabling the user to sign in manually or by restoring a purchase.

## Topics

### Creating the Structure

- [`init(rawValue:)`](asauthorizationcustommethod/init(rawvalue_)~856649.md) — Initializes the object with a custom authorization method.

### Getting the Properties

- [`videoSubscriberAccount`](asauthorizationcustommethod/videosubscriberaccount.md) — A type of authorization that uses a TV provider account to sign in.
- [`restorePurchase`](asauthorizationcustommethod/restorepurchase.md) — A type of authorization that restores an in-app purchase to sign in.
- [`other`](asauthorizationcustommethod/other.md) — A type of authorization that uses a custom sign-in method.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Apple TV authentication

- [`customAuthorizationMethods`](asauthorizationcontroller/customauthorizationmethods.md) — An array of custom authorization methods for the user to choose.
- [`authorizationController(_:didCompleteWithCustomMethod:)`](asauthorizationcontrollerdelegate/authorizationcontroller(__didcompletewithcustommethod_)~be5e8d.md) — Informs the delegate when authorization completes, and specifies the custom method the user selected.
