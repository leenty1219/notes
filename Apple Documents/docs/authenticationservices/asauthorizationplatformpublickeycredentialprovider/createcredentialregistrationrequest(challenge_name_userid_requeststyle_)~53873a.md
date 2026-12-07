---
title: "createCredentialRegistrationRequest(challenge:name:userID:requestStyle:)"
path: /documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider/createcredentialregistrationrequest(challenge:name:userid:requeststyle:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider/createcredentialregistrationrequest(challenge:name:userid:requeststyle:)
kind: method
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# createCredentialRegistrationRequest(challenge:name:userID:requestStyle:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
func createCredentialRegistrationRequest(challenge: Data, name: String, userID: Data, requestStyle: ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest.RequestStyle) -> ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest
```

## Parameters

- `challenge`: The challenge to sign.
- `name`: The user name for the new credential.
- `userID`: An identifier to be stored alongside the credential, which will be returned with the credential when it is used to authenticate.
- `requestStyle`: The style for this request.

## Discussion

Create a request to register a new platform credential.

## See Also

### Creating the request

- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The domain name of the service to register or authorize against.
- [`createCredentialAssertionRequest(challenge:)`](createcredentialassertionrequest(challenge_)~dd9232.md) — Creates an assertion request with a challenge.
- [`createCredentialRegistrationRequest(challenge:name:userID:)`](createcredentialregistrationrequest(challenge_name_userid_)~06670e.md) — Creates a registration request with a challenge, name, and user ID.
