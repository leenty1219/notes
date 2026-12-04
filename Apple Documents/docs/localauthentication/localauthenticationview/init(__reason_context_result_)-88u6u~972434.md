---
title: "init(_:reason:context:result:)"
path: /documentation/localauthentication/localauthenticationview/init(_:reason:context:result:)-88u6u
url: https://developer.apple.com/documentation/localauthentication/localauthenticationview/init(_:reason:context:result:)-88u6u
kind: init
module: LocalAuthentication
platforms: "macOS 13.0+"
---

# init(_:reason:context:result:)

*Initializer*

Creates a new `LocalAuthenticationView`.

**Availability:** macOS 13.0+

```swift
@MainActor @preconcurrency init(_ title: LocalizedStringResource, reason: Text, context: LAContext? = nil, result: @escaping (Result<Void, any Error>) -> Void) where Label == Text
```

## Parameters

- `title`: Title shown below the authentication view.
- `reason`: Localized reason used for policy evaluation.
- `context`: `LAContext` instance used for policy evaluation.
- `result`: Result closure used for reporting the result of authentication.

## Discussion

The view takes `LAContext` instance or creates own one if none provided and starts evaluating `deviceOwnerAuthenticationWithBiometricsOrCompanion` policy. The result of authentication is reported back using `result` closure.
