---
title: "ASAuthorizationProviderExtensionAuthorizationRequest"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# ASAuthorizationProviderExtensionAuthorizationRequest

*Class*

An authorization request that your provider extension handles.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
class ASAuthorizationProviderExtensionAuthorizationRequest
```

## Topics

### Parsing the Request

- [`url`](asauthorizationproviderextensionauthorizationrequest/url.md) — The complete URL of the request, including all components.
- [`httpHeaders`](asauthorizationproviderextensionauthorizationrequest/httpheaders.md) — The HTTP headers of the request.
- [`httpBody`](asauthorizationproviderextensionauthorizationrequest/httpbody.md) — The HTTP body of the request.
- [`realm`](asauthorizationproviderextensionauthorizationrequest/realm.md) — The realm to which the request applies.
- [`requestedOperation`](asauthorizationproviderextensionauthorizationrequest/requestedoperation.md) — The operation for the extension to execute.
- [`ASAuthorizationProviderAuthorizationOperation`](asauthorizationproviderauthorizationoperation.md) — A type that represents an authorization operation.
- [`authorizationOptions`](asauthorizationproviderextensionauthorizationrequest/authorizationoptions.md) — A collection of options associated with the request.

### Getting Context

- [`callerBundleIdentifier`](asauthorizationproviderextensionauthorizationrequest/callerbundleidentifier.md) — The bundle ID of the app making the request.
- [`callerTeamIdentifier`](asauthorizationproviderextensionauthorizationrequest/callerteamidentifier.md) — The team identifier of the app making the request.
- [`localizedCallerDisplayName`](asauthorizationproviderextensionauthorizationrequest/localizedcallerdisplayname.md) — The localized display name of the app making the request.
- [`isCallerManaged`](asauthorizationproviderextensionauthorizationrequest/iscallermanaged.md) — A Boolean value that indicates whether the app making the request is managed.
- [`extensionData`](asauthorizationproviderextensionauthorizationrequest/extensiondata.md) — Extension data from the Mobile Device Management (MDM) configuration.

### Interacting with the User

- [`presentAuthorizationViewController(completion:)`](asauthorizationproviderextensionauthorizationrequest/presentauthorizationviewcontroller(completion_)~284def.md) — Asks the authorization service to show the extension’s view controller to the user.
- [`isUserInterfaceEnabled`](asauthorizationproviderextensionauthorizationrequest/isuserinterfaceenabled.md) — Determines if user interface is available for the current request.

### Completing a Request

- [`complete(authorizationResult:)`](asauthorizationproviderextensionauthorizationrequest/complete(authorizationresult_)~248601.md)
- [`complete()`](asauthorizationproviderextensionauthorizationrequest/complete().md) — Indicates the requested authorization completed with no output.
- [`complete(httpAuthorizationHeaders:)`](asauthorizationproviderextensionauthorizationrequest/complete(httpauthorizationheaders_)~1bdd8c.md) — Indicates the requested authorization succeeded with tokens in the HTTP headers.
- [`complete(httpResponse:httpBody:)`](asauthorizationproviderextensionauthorizationrequest/complete(httpresponse_httpbody_)~9abb54.md) — Indicates the requested authorization succeeded with an HTTP response.
- [`complete(error:)`](asauthorizationproviderextensionauthorizationrequest/complete(error_)~b60750.md) — Indicates the requested authorization failed.

### Canceling a Request

- [`doNotHandle()`](asauthorizationproviderextensionauthorizationrequest/donothandle().md) — Indicates the request wasn’t handled.
- [`cancel()`](asauthorizationproviderextensionauthorizationrequest/cancel().md) — Cancels the request, for example, because the user taps a cancel button.

### Supporting Platform Single Sign-On

- [`loginManager`](asauthorizationproviderextensionauthorizationrequest/loginmanager.md) — The manager that interacts with Platform SSO.

### Instance Properties

- [`callerAuditToken`](asauthorizationproviderextensionauthorizationrequest/calleraudittoken.md)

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

### Starting or Canceling a Request

- [`beginAuthorization(with:)`](asauthorizationproviderextensionauthorizationrequesthandler/beginauthorization(with_)~f0ac48.md) — Tells your request handler to authorize the given request.
- [`cancelAuthorization(with:)`](asauthorizationproviderextensionauthorizationrequesthandler/cancelauthorization(with_)~2eae90.md) — Tells your request handler to cancel the authorization of the given request.
