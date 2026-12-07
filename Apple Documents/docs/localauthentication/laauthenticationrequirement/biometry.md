---
title: "biometry"
path: /documentation/localauthentication/laauthenticationrequirement/biometry
url: https://developer.apple.com/documentation/localauthentication/laauthenticationrequirement/biometry
kind: property
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# biometry

*Type Property*

The requirement that requires biometric authentication.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class var biometry: LAAuthenticationRequirement { get }
```

## Discussion

Authorizations with this requirement fail when biometrics aren’t available on the current device or there aren’t any enrolled biometrics on the current device.

## See Also

### Specifying authentication requirements

- [`default`](default.md) — The requirement that requires user authentication.
- [`biometryCurrentSet`](biometrycurrentset.md) — The requirement that requires user authentication with the current set of biometrics.
- [`biometry(fallback:)`](biometry(fallback_)~f6b82d.md) — Creates a requirement that requires biometric authentication or a fallback requirement that you specify.
