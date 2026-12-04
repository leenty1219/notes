---
title: "createCredentialRegistrationRequest(challenge:name:userID:)"
path: /documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider/createcredentialregistrationrequest(challenge:name:userid:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider/createcredentialregistrationrequest(challenge:name:userid:)
kind: method
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# createCredentialRegistrationRequest(challenge:name:userID:)

*Instance Method*

Creates a registration request with a challenge, name, and user ID.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
func createCredentialRegistrationRequest(challenge: Data, name: String, userID: Data) -> ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest
```

## Parameters

- `challenge`: A stream of bytes that the server provides to prove an authenticator is valid.
- `name`: The name of the user.
- `userID`: A user identifier.

## Return Value

A public key credential registration request.

## See Also

### Creating the request

- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the service to register or authorize against.
- [`createCredentialAssertionRequest(challenge:)`](createcredentialassertionrequest(challenge_)~dd9232.md) — Creates an assertion request with a challenge.
- [`createCredentialRegistrationRequest(challenge:name:userID:requestStyle:)`](createcredentialregistrationrequest(challenge_name_userid_requeststyle_)~53873a.md)
