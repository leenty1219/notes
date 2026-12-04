---
title: "IntentAuthenticationPolicy.alwaysAllowed"
path: /documentation/appintents/intentauthenticationpolicy/alwaysallowed
url: https://developer.apple.com/documentation/appintents/intentauthenticationpolicy/alwaysallowed
kind: case
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentAuthenticationPolicy.alwaysAllowed

*Case*

A policy that allows the app intent to run at any time, including when the device is locked.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
case alwaysAllowed
```

## See Also

### Authentication policies

- [`IntentAuthenticationPolicy.requiresAuthentication`](requiresauthentication.md) — A policy that requires authentication before running the app intent.
- [`IntentAuthenticationPolicy.requiresLocalDeviceAuthentication`](requireslocaldeviceauthentication.md) — A policy that requires the person to unlock the device running the intent.
