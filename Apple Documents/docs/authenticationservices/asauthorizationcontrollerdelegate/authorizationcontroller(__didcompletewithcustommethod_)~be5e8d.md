---
title: "authorizationController(_:didCompleteWithCustomMethod:)"
path: /documentation/authenticationservices/asauthorizationcontrollerdelegate/authorizationcontroller(_:didcompletewithcustommethod:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontrollerdelegate/authorizationcontroller(_:didcompletewithcustommethod:)
kind: method
module: Authentication Services
platforms: "tvOS 15.0+"
---

# authorizationController(_:didCompleteWithCustomMethod:)

*Instance Method*

Informs the delegate when authorization completes, and specifies the custom method the user selected.

**Availability:** tvOS 15.0+

```swift
optional func authorizationController(_ controller: ASAuthorizationController, didCompleteWithCustomMethod method: ASAuthorizationCustomMethod)
```

## Parameters

- `controller`: The controller performing the authorization attempt.
- `method`: The custom method the user selected. For a list of custom methods, see  [`ASAuthorizationCustomMethod`](../asauthorizationcustommethod.md).

## See Also

### Apple TV authentication

- [`customAuthorizationMethods`](../asauthorizationcontroller/customauthorizationmethods.md) — An array of custom authorization methods for the user to choose.
- [`ASAuthorizationCustomMethod`](../asauthorizationcustommethod.md) — The custom authorization method.
