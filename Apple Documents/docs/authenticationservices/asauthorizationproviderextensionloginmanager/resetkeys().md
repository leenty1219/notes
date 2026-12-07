---
title: "resetKeys()"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/resetkeys()
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/resetkeys()
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# resetKeys()

*Instance Method*

Creates new encryption, signing, and Secure Enclave keys.

**Availability:** macOS 13.0+

```swift
func resetKeys()
```

## Discussion

This call permanently destroys the keys and you can’t undo it.

## See Also

### Repairing registrations

- [`userRegistrationsNeedsRepair()`](userregistrationsneedsrepair().md) — Invokes the user registration to run again so the current user can repair it.
- [`deviceRegistrationsNeedsRepair()`](deviceregistrationsneedsrepair().md) — Invokes the device registration to run again so the current user can repair it.
