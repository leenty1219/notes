---
title: "createCredentialRegistrationRequest(challenge:displayName:name:userID:)"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialprovider/createcredentialregistrationrequest(challenge:displayname:name:userid:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialprovider/createcredentialregistrationrequest(challenge:displayname:name:userid:)
kind: method
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# createCredentialRegistrationRequest(challenge:displayName:name:userID:)

*Instance Method*

Creates a registration request with a challenge, display name, and user ID.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func createCredentialRegistrationRequest(challenge: Data, displayName: String, name: String, userID: Data) -> ASAuthorizationSecurityKeyPublicKeyCredentialRegistrationRequest
```

## Parameters

- `challenge`: A stream of bytes that the server provides to prove an authenticator is valid.
- `displayName`: The proper name of the user.
- `name`: The name of the user.
- `userID`: The user’s account identifier.

## Return Value

A security key credential registration request.

## Mentioned in

- [Supporting passkeys](../supporting-passkeys.md)
- [Supporting Security Key Authentication Using Physical Keys](../supporting-security-key-authentication-using-physical-keys.md)

## See Also

### Creating the request

- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the service to authorize against.
- [`createCredentialAssertionRequest(challenge:)`](createcredentialassertionrequest(challenge_)~dd9232.md) — Creates an assertion request with a challenge.
