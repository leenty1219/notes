---
title: "evaluatedPolicyDomainState"
path: /documentation/localauthentication/lacontext/evaluatedpolicydomainstate
url: https://developer.apple.com/documentation/localauthentication/lacontext/evaluatedpolicydomainstate
kind: property
module: Local Authentication
platforms: "iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.11+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0)"
---

# evaluatedPolicyDomainState

*Instance Property*

The current state of the evaluated policy domain.

**Availability:** iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.11+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0)

```swift
var evaluatedPolicyDomainState: Data? { get }
```

## Discussion

The value of this property is non-`nil` when the [`canEvaluatePolicy(_:error:)`](canevaluatepolicy(__error_)~17006b.md) method succeeds for a biometric policy or the person successfully authenticates using biometrics, following a call to [`evaluatePolicy(_:localizedReason:reply:)`](evaluatepolicy(__localizedreason_reply_)~b3f4d8.md). Otherwise, its value is `nil`.

Compare the values you get from successive calls to this property to determine whether the authorized database changed. However, the value you get doesn’t describe the nature of a change; it only lets you detect if a change happens.

> **Note**
>
>  The value of this property is different in different processes, so you can’t compare the value from one app to the value from another app.

## See Also

### Evaluating authentication policies

- [`evaluatePolicy(_:localizedReason:reply:)`](evaluatepolicy(__localizedreason_reply_)~b3f4d8.md) — Evaluates the specified policy.
- [`maxBiometryFailures`](maxbiometryfailures.md) — The number of biometric authentication failures after which the context falls back to another mechanism. *(deprecated)*
