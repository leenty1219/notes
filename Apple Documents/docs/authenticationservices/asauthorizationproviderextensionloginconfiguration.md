---
title: "ASAuthorizationProviderExtensionLoginConfiguration"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration
kind: class
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionLoginConfiguration

*Class*

An interface for configuring platform single sign-on.

**Availability:** macOS 13.0+

```swift
class ASAuthorizationProviderExtensionLoginConfiguration
```

## Mentioned in

- [Creating extensions that support Platform SSO](creating-extensions-that-support-platform-sso.md)
- [Interpreting Platform Single Sign-on authorization scopes](interpreting-platform-single-sign-on-authorization-scopes.md)

## Overview

This class provides login configuration information for platform single sign-on.

## Topics

### Creating the configuration

- [`init(clientID:issuer:tokenEndpointURL:jwksEndpointURL:audience:)`](asauthorizationproviderextensionloginconfiguration/init(clientid_issuer_tokenendpointurl_jwksendpointurl_audience_)~f1f8af.md) — Creates a configuration with the required values.
- [`configuration(openIDConfigurationURL:clientID:issuer:completion:)`](asauthorizationproviderextensionloginconfiguration/configuration(openidconfigurationurl_clientid_issuer_completion_)~924d07.md) — Creates a login configuration using the OpenID configuration.

### Obtaining the required configuration

- [`audience`](asauthorizationproviderextensionloginconfiguration/audience.md) — The audience for validation and requests.
- [`clientID`](asauthorizationproviderextensionloginconfiguration/clientid.md) — The identifier for the client at the identity provider.
- [`jwksEndpointURL`](asauthorizationproviderextensionloginconfiguration/jwksendpointurl.md) — The JSON Web Key Set endpoint URL for keys.
- [`tokenEndpointURL`](asauthorizationproviderextensionloginconfiguration/tokenendpointurl.md) — The token endpoint URL for login requests.
- [`issuer`](asauthorizationproviderextensionloginconfiguration/issuer.md) — The issuer of the identity token that the identity provider returns.

### Obtaining the recommended configuration

- [`accountDisplayName`](asauthorizationproviderextensionloginconfiguration/accountdisplayname.md) — The display name for the account.
- [`invalidCredentialPredicate`](asauthorizationproviderextensionloginconfiguration/invalidcredentialpredicate.md) — The predicate string that identifies invalid credential errors.

### Configuring the server nonce

- [`customNonceRequestValues`](asauthorizationproviderextensionloginconfiguration/customnoncerequestvalues.md) — Custom values to add to the server nonce POST request body.
- [`nonceEndpointURL`](asauthorizationproviderextensionloginconfiguration/nonceendpointurl.md) — The URL to retrieve a one-time use value from the server.
- [`nonceResponseKeypath`](asauthorizationproviderextensionloginconfiguration/nonceresponsekeypath.md) — The keypath in the response that contains the one-time use value.
- [`serverNonceClaimName`](asauthorizationproviderextensionloginconfiguration/servernonceclaimname.md) — The name of the claim to include in authentication requests.

### Configuring the previous refresh token

- [`includePreviousRefreshTokenInLoginRequest`](asauthorizationproviderextensionloginconfiguration/includepreviousrefreshtokeninloginrequest.md) — A Boolean value that indicates whether to include the previous refresh token in the authentation request.
- [`previousRefreshTokenClaimName`](asauthorizationproviderextensionloginconfiguration/previousrefreshtokenclaimname.md) — The claim name for the previous single sign-on token value in the authentication request.

### Customizing the authentication request

- [`setCustomAssertionRequestBodyClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomassertionrequestbodyclaims(__)~0a81d9.md) — Adds the custom claims to the embedded assertion request body.
- [`setCustomAssertionRequestHeaderClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomassertionrequestheaderclaims(__)~6765df.md) — Adds the custom claims to the embedded assertion request header.
- [`setCustomLoginRequestBodyClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomloginrequestbodyclaims(__)~27b791.md) — Adds the custom claims to the login request body.
- [`setCustomLoginRequestHeaderClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomloginrequestheaderclaims(__)~cc2e7c.md) — Adds the custom claims to the login request header.
- [`additionalScopes`](asauthorizationproviderextensionloginconfiguration/additionalscopes.md) — A set of extra scopes to add to the base for the authentication request.
- [`customLoginRequestValues`](asauthorizationproviderextensionloginconfiguration/customloginrequestvalues.md) — Provider-supplied values to add to the login POST request body.
- [`kerberosTicketMappings`](asauthorizationproviderextensionloginconfiguration/kerberosticketmappings.md) — The set of ticket mappings the system uses to import Kerberos tickets from the single sign-on token.

### Instance Properties

- [`additionalAuthorizationScopes`](asauthorizationproviderextensionloginconfiguration/additionalauthorizationscopes.md)
- [`customFederationUserPreauthenticationRequestValues`](asauthorizationproviderextensionloginconfiguration/customfederationuserpreauthenticationrequestvalues.md)
- [`customKeyExchangeRequestValues`](asauthorizationproviderextensionloginconfiguration/customkeyexchangerequestvalues.md)
- [`customKeyRequestValues`](asauthorizationproviderextensionloginconfiguration/customkeyrequestvalues.md)
- [`customRefreshRequestValues`](asauthorizationproviderextensionloginconfiguration/customrefreshrequestvalues.md)
- [`customRequestJWTParameterName`](asauthorizationproviderextensionloginconfiguration/customrequestjwtparametername.md)
- [`deviceContext`](asauthorizationproviderextensionloginconfiguration/devicecontext.md)
- [`federationMEXURL`](asauthorizationproviderextensionloginconfiguration/federationmexurl.md)
- [`federationMEXURLKeypath`](asauthorizationproviderextensionloginconfiguration/federationmexurlkeypath.md)
- [`federationPredicate`](asauthorizationproviderextensionloginconfiguration/federationpredicate.md)
- [`federationRequestURN`](asauthorizationproviderextensionloginconfiguration/federationrequesturn.md)
- [`federationType`](asauthorizationproviderextensionloginconfiguration/federationtype-swift.property.md)
- [`federationUserPreauthenticationURL`](asauthorizationproviderextensionloginconfiguration/federationuserpreauthenticationurl.md)
- [`groupRequestClaimName`](asauthorizationproviderextensionloginconfiguration/grouprequestclaimname.md)
- [`groupResponseClaimName`](asauthorizationproviderextensionloginconfiguration/groupresponseclaimname.md)
- [`jwksTrustedRootCertificates`](asauthorizationproviderextensionloginconfiguration/jwkstrustedrootcertificates-5y2pc.md)
- [`keyEndpointURL`](asauthorizationproviderextensionloginconfiguration/keyendpointurl.md)
- [`loginRequestEncryptionAPVPrefix`](asauthorizationproviderextensionloginconfiguration/loginrequestencryptionapvprefix.md)
- [`loginRequestEncryptionPublicKey`](asauthorizationproviderextensionloginconfiguration/loginrequestencryptionpublickey.md)
- [`refreshEndpointURL`](asauthorizationproviderextensionloginconfiguration/refreshendpointurl.md)
- [`uniqueIdentifierClaimName`](asauthorizationproviderextensionloginconfiguration/uniqueidentifierclaimname.md)
- [`userSecureEnclaveKeyBiometricPolicy`](asauthorizationproviderextensionloginconfiguration/usersecureenclavekeybiometricpolicy-swift.property.md)
- [`authorizationURL`](asauthorizationproviderextensionloginconfiguration/authorizationurl.md)
- [`authorizationURLKeypath`](asauthorizationproviderextensionloginconfiguration/authorizationurlkeypath.md)
- [`fallbackFederationType`](asauthorizationproviderextensionloginconfiguration/fallbackfederationtype.md)
- [`hpkeAuthPublicKey`](asauthorizationproviderextensionloginconfiguration/hpkeauthpublickey.md)
- [`hpkePreSharedKey`](asauthorizationproviderextensionloginconfiguration/hpkepresharedkey.md)
- [`hpkePreSharedKeyID`](asauthorizationproviderextensionloginconfiguration/hpkepresharedkeyid.md)
- [`includePlatformSSOAuthorizationScopes`](asauthorizationproviderextensionloginconfiguration/includeplatformssoauthorizationscopes.md)
- [`loginRequestEncryptionAlgorithm`](asauthorizationproviderextensionloginconfiguration/loginrequestencryptionalgorithm.md)
- [`loginRequestHPKEPreSharedKey`](asauthorizationproviderextensionloginconfiguration/loginrequesthpkepresharedkey.md)
- [`loginRequestHPKEPreSharedKeyID`](asauthorizationproviderextensionloginconfiguration/loginrequesthpkepresharedkeyid.md)
- [`serverNonceExpirationTime`](asauthorizationproviderextensionloginconfiguration/servernonceexpirationtime.md)

### Instance Methods

- [`setCustomKeyExchangeRequestBodyClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomkeyexchangerequestbodyclaims(__)~ca415b.md)
- [`setCustomKeyExchangeRequestHeaderClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomkeyexchangerequestheaderclaims(__)~283f8d.md)
- [`setCustomKeyRequestBodyClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomkeyrequestbodyclaims(__)~84c8b2.md)
- [`setCustomKeyRequestHeaderClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomkeyrequestheaderclaims(__)~fe30e7.md)
- [`setCustomRefreshRequestBodyClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomrefreshrequestbodyclaims(__)~c74ec7.md)
- [`setCustomRefreshRequestHeaderClaims(_:)`](asauthorizationproviderextensionloginconfiguration/setcustomrefreshrequestheaderclaims(__)~1f558b.md)

### Structures

- [`ASAuthorizationProviderExtensionLoginConfiguration.UserSecureEnclaveKeyBiometricPolicy`](asauthorizationproviderextensionloginconfiguration/usersecureenclavekeybiometricpolicy-swift.struct.md)

### Enumerations

- [`ASAuthorizationProviderExtensionLoginConfiguration.FederationType`](asauthorizationproviderextensionloginconfiguration/federationtype-swift.enum.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Configuration

- [Configuring authentication with the identity provider (IdP)](configuring-authentication-with-the-identity-provider-idp.md) — Specify how Platform SSO authenticates with the identity provider.
- [Interpreting Platform Single Sign-on authorization scopes](interpreting-platform-single-sign-on-authorization-scopes.md) — Use authorization scopes to apply authentication policies.
- [`ASAuthorizationProviderExtensionLoginManager`](asauthorizationproviderextensionloginmanager.md) — An interface to maintain platform single sign-on (SSO) during authentication and registration.
