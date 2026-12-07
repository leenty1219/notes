---
title: "createCredentialAssertionRequest(challenge:)"
path: /documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider/createcredentialassertionrequest(challenge:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider/createcredentialassertionrequest(challenge:)
kind: method
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# createCredentialAssertionRequest(challenge:)

*Instance Method*

Creates an assertion request with a challenge.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
func createCredentialAssertionRequest(challenge: Data) -> ASAuthorizationPlatformPublicKeyCredentialAssertionRequest
```

## Parameters

- `challenge`: A stream of bytes that the server provides to prove an authenticator is valid.

## Return Value

A public key credential registration request.

## See Also

### Creating the request

- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the service to register or authorize against.
- [`createCredentialRegistrationRequest(challenge:name:userID:)`](createcredentialregistrationrequest(challenge_name_userid_)~06670e.md) — Creates a registration request with a challenge, name, and user ID.
- [`createCredentialRegistrationRequest(challenge:name:userID:requestStyle:)`](createcredentialregistrationrequest(challenge_name_userid_requeststyle_)~53873a.md)
