---
title: "default"
path: /documentation/localauthentication/laauthenticationrequirement/default
url: https://developer.apple.com/documentation/localauthentication/laauthenticationrequirement/default
kind: property
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# default

*Type Property*

The requirement that requires user authentication.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class var `default`: LAAuthenticationRequirement { get }
```

## See Also

### Specifying authentication requirements

- [`biometry`](biometry.md) — The requirement that requires biometric authentication.
- [`biometryCurrentSet`](biometrycurrentset.md) — The requirement that requires user authentication with the current set of biometrics.
- [`biometry(fallback:)`](biometry(fallback_)~f6b82d.md) — Creates a requirement that requires biometric authentication or a fallback requirement that you specify.
