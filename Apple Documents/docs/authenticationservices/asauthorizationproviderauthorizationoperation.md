---
title: "ASAuthorizationProviderAuthorizationOperation"
path: /documentation/authenticationservices/asauthorizationproviderauthorizationoperation
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderauthorizationoperation
kind: struct
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# ASAuthorizationProviderAuthorizationOperation

*Structure*

A type that represents an authorization operation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
struct ASAuthorizationProviderAuthorizationOperation
```

## Topics

### Handling Configuration Removal

- [`configurationRemoved`](asauthorizationproviderauthorizationoperation/configurationremoved.md) — An operation the system invokes when the extension configuration is removed from the system.

### Creating Operations

- [`init(_:)`](asauthorizationproviderauthorizationoperation/init(__)~00a2b9.md) — Creates an authorization operation using the specified string value.
- [`init(rawValue:)`](asauthorizationproviderauthorizationoperation/init(rawvalue_)~856649.md) — Creates an authorization operation using the specified raw string value.

### Type Properties

- [`directRequest`](asauthorizationproviderauthorizationoperation/directrequest.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Parsing the Request

- [`url`](asauthorizationproviderextensionauthorizationrequest/url.md) — The complete URL of the request, including all components.
- [`httpHeaders`](asauthorizationproviderextensionauthorizationrequest/httpheaders.md) — The HTTP headers of the request.
- [`httpBody`](asauthorizationproviderextensionauthorizationrequest/httpbody.md) — The HTTP body of the request.
- [`realm`](asauthorizationproviderextensionauthorizationrequest/realm.md) — The realm to which the request applies.
- [`requestedOperation`](asauthorizationproviderextensionauthorizationrequest/requestedoperation.md) — The operation for the extension to execute.
- [`authorizationOptions`](asauthorizationproviderextensionauthorizationrequest/authorizationoptions.md) — A collection of options associated with the request.
