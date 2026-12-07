---
title: "ASAuthorizationController.RequestOptions"
path: /documentation/authenticationservices/asauthorizationcontroller/requestoptions
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontroller/requestoptions
kind: struct
module: Authentication Services
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# ASAuthorizationController.RequestOptions

*Structure*

Options that modify how a controller performs authorization requests.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
struct RequestOptions
```

## Topics

### Initializers

- [`init(rawValue:)`](requestoptions/init(rawvalue_)~856649.md)

### Constants

- [`preferImmediatelyAvailableCredentials`](requestoptions/preferimmediatelyavailablecredentials.md) — Tells the authorization controller to prefer credentials that are immediately available on the local device.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Executing requests

- [`performRequests()`](performrequests().md) — Starts the specified authorization flows during controller initialization.
- [`performRequests(options:)`](performrequests(options_)~536629.md) — Starts the specified authorization flows during controller initialization.
- [`performAutoFillAssistedRequests()`](performautofillassistedrequests().md) — Initiates the authorization flows for requests that support AutoFill presentation.
- [`cancel()`](cancel().md) — Cancels any active authorization requests.
