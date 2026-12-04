---
title: "createCredentialAssertionRequest(clientData:)"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialassertionrequest(clientdata:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq/createcredentialassertionrequest(clientdata:)
kind: method
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+"
---

# createCredentialAssertionRequest(clientData:)

*Instance Method*

Create a credential assertion request, for authenticating to the relying party.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.6+, macOS 13.5+

```swift
func createCredentialAssertionRequest(clientData: ASPublicKeyCredentialClientData) -> ASAuthorizationPlatformPublicKeyCredentialAssertionRequest
```

## Parameters

- `clientData`: The client data that contains the reply to the relying party’s challenge.

## Return Value

The credential assertion request, that you pass to [`ASAuthorizationController`](../asauthorizationcontroller.md).

## See Also

### Creating requests

- [`createCredentialRegistrationRequest(clientData:name:userID:)`](createcredentialregistrationrequest(clientdata_name_userid_)~7edd54.md) — Create a credential registration request, for registering a new passkey with the relying party.
- [`createCredentialRegistrationRequest(clientData:name:userID:requestStyle:)`](createcredentialregistrationrequest(clientdata_name_userid_requeststyle_)~21b0bf.md)
