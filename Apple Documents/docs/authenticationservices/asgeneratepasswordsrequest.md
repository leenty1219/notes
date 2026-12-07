---
title: "ASGeneratePasswordsRequest"
path: /documentation/authenticationservices/asgeneratepasswordsrequest
url: https://developer.apple.com/documentation/authenticationservices/asgeneratepasswordsrequest
kind: class
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# ASGeneratePasswordsRequest

*Class*

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
class ASGeneratePasswordsRequest
```

## Topics

### Initializers

- [`init(coder:)`](asgeneratepasswordsrequest/init(coder_)~4dd5ba.md)
- [`init(serviceIdentifier:passwordFieldPasswordRules:confirmPasswordFieldPasswordRules:passwordRulesFromQuirks:)`](asgeneratepasswordsrequest/init(serviceidentifier_passwordfieldpasswordrules_confirmpasswordfieldpasswordrules_passwordrulesfromquirks_)~5ad1be.md)

### Instance Properties

- [`confirmPasswordFieldPasswordRules`](asgeneratepasswordsrequest/confirmpasswordfieldpasswordrules.md) — Developer provided password rules for a “confirm password” field.
- [`passwordFieldPasswordRules`](asgeneratepasswordsrequest/passwordfieldpasswordrules.md) — Developer provided password rules.
- [`passwordRulesFromQuirks`](asgeneratepasswordsrequest/passwordrulesfromquirks.md) — Password rules from https://github.com/apple/password-manager-resources
- [`serviceIdentifier`](asgeneratepasswordsrequest/serviceidentifier.md) — The identifier of the service for which the the credential would be associated.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
