---
title: "biometry(fallback:)"
path: /documentation/localauthentication/laauthenticationrequirement/biometry(fallback:)
url: https://developer.apple.com/documentation/localauthentication/laauthenticationrequirement/biometry(fallback:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# biometry(fallback:)

*Type Method*

Creates a requirement that requires biometric authentication or a fallback requirement that you specify.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class func biometry(fallback: LABiometryFallbackRequirement) -> Self
```

## Parameters

- `fallback`: A requirement to use a fallback if biometric authentication fails or is unavailable, or if the user prefers not to use biometric authentication.

## Return Value

Returns a requirement that requires biometric authentication or a fallback requirement that you specify.

## See Also

### Specifying authentication requirements

- [`default`](default.md) — The requirement that requires user authentication.
- [`biometry`](biometry.md) — The requirement that requires biometric authentication.
- [`biometryCurrentSet`](biometrycurrentset.md) — The requirement that requires user authentication with the current set of biometrics.
