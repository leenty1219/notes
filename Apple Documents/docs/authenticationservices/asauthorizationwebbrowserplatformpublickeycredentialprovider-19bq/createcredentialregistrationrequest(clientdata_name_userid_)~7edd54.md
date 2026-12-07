---
title: "createCredentialRegistrationRequest(clientData:name:userID:)"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialregistrationrequest(clientdata:name:userid:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialregistrationrequest(clientdata:name:userid:)
kind: method
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+"
---

# createCredentialRegistrationRequest(clientData:name:userID:)

*Instance Method*

Create a credential registration request, for registering a new passkey with the relying party.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+

```swift
func createCredentialRegistrationRequest(clientData: ASPublicKeyCredentialClientData, name: String, userID: Data) -> ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest
```

## Parameters

- `clientData`: The client data that contains the reply to the relying party’s challenge.
- `name`: The person’s user name for their account with the relying party.
- `userID`: A unique identifier for the person’s account with the relying party.

## Return Value

The credential registration request, that you pass to [`ASAuthorizationController`](../asauthorizationcontroller.md).

## See Also

### Creating requests

- [`createCredentialAssertionRequest(clientData:)`](createcredentialassertionrequest(clientdata_)~2b06e3.md) — Create a credential assertion request, for authenticating to the relying party.
- [`createCredentialRegistrationRequest(clientData:name:userID:requestStyle:)`](createcredentialregistrationrequest(clientdata_name_userid_requeststyle_)~21b0bf.md)
