---
title: "configuration(openIDConfigurationURL:clientID:issuer:completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/configuration(openidconfigurationurl:clientid:issuer:completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/configuration(openidconfigurationurl:clientid:issuer:completion:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# configuration(openIDConfigurationURL:clientID:issuer:completion:)

*Type Method*

Creates a login configuration using the OpenID configuration.

**Availability:** macOS 13.0+

```swift
class func configuration(openIDConfigurationURL: URL, clientID: String, issuer: String?, completion: @escaping @Sendable (ASAuthorizationProviderExtensionLoginConfiguration?, (any Error)?) -> Void)
```
*Platforms: macOS*

```swift
class func configuration(openIDConfigurationURL: URL, clientID: String, issuer: String?) async throws -> ASAuthorizationProviderExtensionLoginConfiguration
```
*Platforms: macOS*

## Parameters

- `openIDConfigurationURL`: The base URL to retrieve the `/.well-known/openid-configuration` file.
- `clientID`: The `client_id` for the Apple platform SSO login at the identity provider.
- `issuer`: The `issuer` for the requests that validate responses.
- `completion`: The completion block the system calls upon completion or error.

## See Also

### Creating the configuration

- [`init(clientID:issuer:tokenEndpointURL:jwksEndpointURL:audience:)`](init(clientid_issuer_tokenendpointurl_jwksendpointurl_audience_)~f1f8af.md) — Creates a configuration with the required values.
