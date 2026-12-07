---
title: "storeBusy"
path: /documentation/authenticationservices/ascredentialidentitystoreerror/storebusy
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystoreerror/storebusy
kind: property
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# storeBusy

*Type Property*

The operation failed because the credential identity store is busy.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
static var storeBusy: ASCredentialIdentityStoreError.Code { get }
```

## Discussion

Attempt the operation again at a later time.

## See Also

### Error domain

- [`errorDomain`](errordomain.md)
- [`ASCredentialIdentityStoreErrorDomain`](../ascredentialidentitystoreerrordomain.md) — The domain for a credential identity store error.
- [`internalError`](internalerror.md) — The operation failed due to an internal error.
- [`storeDisabled`](storedisabled.md) — The operation failed because the credential identity store is disabled.
- [`ASCredentialIdentityStoreError.Code`](code.md) — Constants that represent credential identity store error codes.
