---
title: "reportAllAcceptedPublicKeyCredentials(relyingPartyIdentifier:userHandle:acceptedCredentialIDs:)"
path: /documentation/authenticationservices/ascredentialupdater/reportallacceptedpublickeycredentials(relyingpartyidentifier:userhandle:acceptedcredentialids:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialupdater/reportallacceptedpublickeycredentials(relyingpartyidentifier:userhandle:acceptedcredentialids:)
kind: method
module: Authentication Services
platforms: "iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)"
---

# reportAllAcceptedPublicKeyCredentials(relyingPartyIdentifier:userHandle:acceptedCredentialIDs:)

*Instance Method*

Provides credential managers with a snapshot of all credential identifiers accepted for a given user handle.

**Availability:** iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)

```swift
final func reportAllAcceptedPublicKeyCredentials(relyingPartyIdentifier: String, userHandle: Data, acceptedCredentialIDs: [Data]) async throws
```

## Parameters

- `relyingPartyIdentifier`: The relying party, typically a website, for which to save the credential.
- `userHandle`: The user identifier.
- `acceptedCredentialIDs`: An array of identifiers that uniquely identifies the accepted credentials.

## Discussion

If your app allows someone to revoke a passkey or create a new one, call this method to report all credentials still accepted after the change. Credential managers can act on this report by removing or hiding any credentials not present in `acceptedCredentialIDs`, which prevents display of invalid passkeys during later sign ins.

You can also call this method periodically, such as by invoking it on every sign in. This sort of periodic check in helps keep credential managers up to date.

This call shares the updated credential data with all enabled credential managers installed on the system.

> **Throws**
>
> This method throws [`ASAuthorizationError`](../asauthorizationerror-swift.struct.md) if the system failed to accept the update.
