---
title: "ASAuthorizationProviderExtensionRegistrationResult.failed"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationresult/failed
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationresult/failed
kind: case
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionRegistrationResult.failed

*Case*

The registration fails to complete and the system retries later.

**Availability:** macOS 13.0+

```swift
case failed
```

## Mentioned in

- [Registering devices and users](../registering-devices-and-users.md)

## See Also

### Identifying the results

- [`ASAuthorizationProviderExtensionRegistrationResult.failedNoRetry`](failednoretry.md) — The registration fails to complete and the system doesn’t retry later.
- [`ASAuthorizationProviderExtensionRegistrationResult.success`](success.md) — The registration succeeds.
- [`ASAuthorizationProviderExtensionRegistrationResult.userInterfaceRequired`](userinterfacerequired.md) — The user interface is required to complete registration.
