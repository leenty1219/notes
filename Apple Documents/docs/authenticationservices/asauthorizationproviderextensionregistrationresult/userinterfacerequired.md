---
title: "ASAuthorizationProviderExtensionRegistrationResult.userInterfaceRequired"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationresult/userinterfacerequired
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationresult/userinterfacerequired
kind: case
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionRegistrationResult.userInterfaceRequired

*Case*

The user interface is required to complete registration.

**Availability:** macOS 13.0+

```swift
case userInterfaceRequired
```

## See Also

### Identifying the results

- [`ASAuthorizationProviderExtensionRegistrationResult.failed`](failed.md) — The registration fails to complete and the system retries later.
- [`ASAuthorizationProviderExtensionRegistrationResult.failedNoRetry`](failednoretry.md) — The registration fails to complete and the system doesn’t retry later.
- [`ASAuthorizationProviderExtensionRegistrationResult.success`](success.md) — The registration succeeds.
