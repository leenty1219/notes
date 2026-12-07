---
title: "createCredentialAssertionRequest(challenge:)"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialprovider/createcredentialassertionrequest(challenge:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialprovider/createcredentialassertionrequest(challenge:)
kind: method
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# createCredentialAssertionRequest(challenge:)

*Instance Method*

Creates an assertion request with a challenge.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func createCredentialAssertionRequest(challenge: Data) -> ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest
```

## Parameters

- `challenge`: A stream of bytes that the server provides to prove an authenticator is valid.

## Return Value

A security key credential registration request.

## See Also

### Creating the request

- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the service to authorize against.
- [`createCredentialRegistrationRequest(challenge:displayName:name:userID:)`](createcredentialregistrationrequest(challenge_displayname_name_userid_)~8f0184.md) — Creates a registration request with a challenge, display name, and user ID.
