---
title: "maxBiometryFailures"
path: /documentation/localauthentication/lacontext/maxbiometryfailures
url: https://developer.apple.com/documentation/localauthentication/lacontext/maxbiometryfailures
kind: property
module: Local Authentication
platforms: "iOS 8.3+ (deprecated 9.0), iPadOS 8.3+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10.3+ (deprecated 10.11), visionOS 1.0+ (deprecated 1.0)"
---

# maxBiometryFailures

*Instance Property*

The number of biometric authentication failures after which the context falls back to another mechanism.

**Availability:** iOS 8.3+ (deprecated 9.0), iPadOS 8.3+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10.3+ (deprecated 10.11), visionOS 1.0+ (deprecated 1.0)

```swift
var maxBiometryFailures: NSNumber? { get set }
```

## Discussion

Biometry lockout happens after too many wrong attempts, regardless of how you set this property.

## See Also

### Evaluating authentication policies

- [`evaluatePolicy(_:localizedReason:reply:)`](evaluatepolicy(__localizedreason_reply_)~b3f4d8.md) — Evaluates the specified policy.
- [`evaluatedPolicyDomainState`](evaluatedpolicydomainstate.md) — The current state of the evaluated policy domain. *(deprecated)*
