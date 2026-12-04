---
title: "ASAuthorizationAppleIDButton.ButtonType"
path: /documentation/authenticationservices/asauthorizationappleidbutton/buttontype
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidbutton/buttontype
kind: enum
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# ASAuthorizationAppleIDButton.ButtonType

*Enumeration*

A type for the authorization button.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
enum ButtonType
```

## Topics

### Choosing a Button Type

- [`ASAuthorizationAppleIDButton.ButtonType.continue`](buttontype/continue.md) — A button type that continues the Sign in with Apple authorization process.
- [`default`](buttontype/default.md) — A default button type for the Sign in with Apple authorization process.
- [`ASAuthorizationAppleIDButton.ButtonType.signUp`](buttontype/signup.md) — A button type that allows the user to sign up for Sign in with Apple.
- [`ASAuthorizationAppleIDButton.ButtonType.signIn`](buttontype/signin.md) — A button type that performs authorization using Sign in with Apple.

### Initializers

- [`init(rawValue:)`](buttontype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Styling the Button

- [`cornerRadius`](cornerradius.md) — The radius, in points, for the rounded corners on the Apple ID sign-in button.
- [`ASAuthorizationAppleIDButton.Style`](style.md) — A style for the authorization button.
