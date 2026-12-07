---
title: "IntentAuthenticationPolicy"
path: /documentation/appintents/intentauthenticationpolicy
url: https://developer.apple.com/documentation/appintents/intentauthenticationpolicy
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentAuthenticationPolicy

*Enumeration*

The authentication policies you can apply to an app intent when it runs.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum IntentAuthenticationPolicy
```

## Topics

### Authentication policies

- [`IntentAuthenticationPolicy.alwaysAllowed`](intentauthenticationpolicy/alwaysallowed.md) — A policy that allows the app intent to run at any time, including when the device is locked.
- [`IntentAuthenticationPolicy.requiresAuthentication`](intentauthenticationpolicy/requiresauthentication.md) — A policy that requires authentication before running the app intent.
- [`IntentAuthenticationPolicy.requiresLocalDeviceAuthentication`](intentauthenticationpolicy/requireslocaldeviceauthentication.md) — A policy that requires the person to unlock the device running the intent.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Specifying the authentication policy

- [`authenticationPolicy`](appintent/authenticationpolicy.md) — The authentication policy to enforce when running the app intent.
