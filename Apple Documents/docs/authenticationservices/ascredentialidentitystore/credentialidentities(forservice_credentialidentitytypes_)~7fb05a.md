---
title: "credentialIdentities(forService:credentialIdentityTypes:)"
path: /documentation/authenticationservices/ascredentialidentitystore/credentialidentities(forservice:credentialidentitytypes:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/credentialidentities(forservice:credentialidentitytypes:)
kind: method
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, visionOS 1.1+"
---

# credentialIdentities(forService:credentialIdentityTypes:)

*Instance Method*

Retrieves an array of all previously saved credential identities in the store for your extension.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, visionOS 1.1+

```swift
func credentialIdentities(forService serviceIdentifier: ASCredentialServiceIdentifier? = nil, credentialIdentityTypes: ASCredentialIdentityStore.IdentityTypes = []) async -> [any ASCredentialIdentity]
```

## Parameters

- `serviceIdentifier`: An [`ASCredentialServiceIdentifier`](../ascredentialserviceidentifier.md) that limits results to only that service. Pass `nil` to get credential identities for all services. Defaults to `nil`.
- `credentialIdentityTypes`: An array of [`ASCredentialIdentityStore.IdentityTypes`](identitytypes.md) that limits results to only those types. Pass `[]` to get credential identities for all types. Defaults to `[]`.

## Return Value

An array of previously saved credential identities that match the identifier and identity type criteria.

## See Also

### Fetching saved credential identities

- [`ASCredentialServiceIdentifier`](../ascredentialserviceidentifier.md) — An identifier representing a particular service for which the user needs a credential, like a web site.
- [`ASCredentialIdentityStore.IdentityTypes`](identitytypes.md) — The defined identity types for use in retrieving credentials.
