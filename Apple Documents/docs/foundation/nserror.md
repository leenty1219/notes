---
title: "NSError"
path: /documentation/foundation/nserror
url: https://developer.apple.com/documentation/foundation/nserror
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSError

*Class*

Information about an error condition including a domain, a domain-specific error code, and application-specific information.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSError
```

## Overview

Objective-C methods can signal an error condition by returning an [`NSError`](nserror.md) object by reference, which provides additional information about the kind of error and any underlying cause, if one can be determined. An [`NSError`](nserror.md) object may also provide localized error descriptions suitable for display to the user in its user info dictionary. See [Error Handling Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ErrorHandlingCocoa/ErrorHandling/ErrorHandling.html#//apple_ref/doc/uid/TP40001806) for more information.

Methods in Foundation and other Cocoa frameworks most often produce errors in the Cocoa error domain ([`NSCocoaErrorDomain`](nscocoaerrordomain.md)); error codes for the Cocoa Error Domain are documented in the [Foundation Constants](foundation-constants.md). There are also predefined domains corresponding to Mach ([`NSMachErrorDomain`](nsmacherrordomain.md)), POSIX ([`NSPOSIXErrorDomain`](nsposixerrordomain.md)), and Carbon ([`NSOSStatusErrorDomain`](nsosstatuserrordomain.md)) errors.

[`NSError`](nserror.md) is “toll-free bridged” with its Core Foundation counterpart, [`CFError`](../corefoundation/cferror.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

### Subclassing Notes

Applications may choose to create subclasses of `NSError`, for example, to provide better localized error strings by overriding [`localizedDescription`](nserror/localizeddescription.md).

## Topics

### Creating Error Objects

- [`init(domain:code:userInfo:)`](nserror/init(domain_code_userinfo_)~5f42e6.md) — Returns an `NSError` object initialized for a given domain and code with a given `userInfo` dictionary.

### Getting Error Properties

- [`code`](nserror/code.md) — The error code.
- [`domain`](nserror/domain.md) — A string containing the error domain.
- [`userInfo`](nserror/userinfo.md) — The user info dictionary.

### Getting a Localized Error Description

- [`localizedDescription`](nserror/localizeddescription.md) — A string containing the localized description of the error.
- [`localizedRecoveryOptions`](nserror/localizedrecoveryoptions.md) — An array containing the localized titles of buttons appropriate for displaying in an alert panel.
- [`localizedRecoverySuggestion`](nserror/localizedrecoverysuggestion.md) — A string containing the localized recovery suggestion for the error.
- [`localizedFailureReason`](nserror/localizedfailurereason.md) — A string containing the localized explanation of the reason for the error.

### Providing Error User Info

- [`setUserInfoValueProvider(forDomain:provider:)`](nserror/setuserinfovalueprovider(fordomain_provider_)~c6ff51.md) — Specifies a block to call when the corresponding property is not present in the user info dictionary.
- [`userInfoValueProvider(forDomain:)`](nserror/userinfovalueprovider(fordomain_)~168f97.md) — Returns any user info provider specified for a given error domain.
- [`ErrorUserInfoKey`](erroruserinfokey.md) — These keys may exist in the user info dictionary.
- [`NSError.UserInfoKey`](nserror/userinfokey.md) — These keys may exist in the user info dictionary.

### Getting the Error Recovery Attempter

- [`recoveryAttempter`](nserror/recoveryattempter.md) — The object in the user info dictionary corresponding to the [`NSRecoveryAttempterErrorKey`](nsrecoveryattemptererrorkey.md) key.
- [NSErrorRecoveryAttempting](nserrorrecoveryattempting.md) — A set of methods that provide options to recover from an error.

### Displaying a Help Anchor

- [`helpAnchor`](nserror/helpanchor.md) — A string to display in response to an alert panel help anchor button being pressed.

### Supporting Types

- [`ErrorPointer`](errorpointer.md)
- [`NSErrorPointer`](nserrorpointer.md)
- [`NSErrorDomain`](nserrordomain.md)

### Error Domains

- [`NSCocoaErrorDomain`](nscocoaerrordomain.md) — Cocoa errors
- [`NSPOSIXErrorDomain`](nsposixerrordomain.md) — POSIX/BSD errors
- [`NSOSStatusErrorDomain`](nsosstatuserrordomain.md) — Mac OS 9/Carbon errors
- [`NSMachErrorDomain`](nsmacherrordomain.md) — Mach errors
- [`NSURLErrorDomain`](nsurlerrordomain.md) — URL loading system errors
- [`NSStreamSOCKSErrorDomain`](nsstreamsockserrordomain.md) — The error domain used by `NSError` when reporting SOCKS errors.
- [`NSStreamSocketSSLErrorDomain`](nsstreamsocketsslerrordomain.md) — The error domain used by `NSError` when reporting SSL errors.

### Error Codes

- [`CocoaError`](cocoaerror.md) — Describes errors within the Cocoa error domain.
- [`MachError`](macherror.md) — Describes an error in the Mach error domain.
- [`POSIXError`](posixerror.md) — Describes an error in the POSIX error domain.
- [NSError Codes](1448136-nserror-codes.md) — Error codes in the Cocoa error domain.

### Initializers

- [`init()`](nserror/init().md) *(deprecated)*
- [`init(coder:)`](nserror/init(coder_)~4dd5ba.md)

### Instance Properties

- [`underlyingErrors`](nserror/underlyingerrors.md)

### Type Methods

- [`fileProviderErrorForCollision(with:)`](nserror/fileprovidererrorforcollision(with_)~688cef.md) — Returns a properly formatted error object with a `NSFileProviderItemCollisionError` error code.
- [`fileProviderErrorForNonExistentItem(withIdentifier:)`](nserror/fileprovidererrorfornonexistentitem(withidentifier_)~81953a.md)
- [`fileProviderErrorForRejectedDeletion(of:)`](nserror/fileprovidererrorforrejecteddeletion(of_)~b5f6ff.md)
- [`new()`](nserror/new().md) *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### User-Relevant Errors

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`LocalizedError`](localizederror.md) — A specialized error that provides localized messages describing the error and why it occurred.
- [`RecoverableError`](recoverableerror.md) — A specialized error that may be recoverable by presenting several potential recovery options to the user.
- [`CustomNSError`](customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
