---
title: "LAContext"
path: /documentation/localauthentication/lacontext
url: https://developer.apple.com/documentation/localauthentication/lacontext
kind: class
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+"
---

# LAContext

*Class*

A mechanism for evaluating authentication policies and access controls.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+

```swift
class LAContext
```

## Overview

You use an authentication context to evaluate the user’s identity, either with biometrics like Touch ID or Face ID, or by supplying the device passcode. The context handles user interaction, and also interfaces to the Secure Enclave, the underlying hardware element that manages biometric data. You create and configure the context, and ask it to carry out the authentication. You then receive an asynchronous callback, which provides an indication of authentication success or failure, and an error instance that explains the reason for a failure, if any.

> **Important**
>
>  Include the [NSFaceIDUsageDescription](https://developer.apple.com/library/content/documentation/General/Reference/InfoPlistKeyReference/Articles/CocoaKeys.html#//apple_ref/doc/uid/TP40009251-SW75) key in your app’s `Info.plist` file if your app allows biometric authentication. Otherwise, authorization requests may fail.

## Topics

### Checking availability

- [`canEvaluatePolicy(_:error:)`](lacontext/canevaluatepolicy(__error_)~17006b.md) — Assesses whether authentication can proceed for a given policy.
- [`LAPolicy`](lapolicy.md) — The set of available local authentication policies.
- [`biometryType`](lacontext/biometrytype.md) — The type of biometric authentication supported by the device.
- [`LABiometryType`](labiometrytype.md) — The set of available biometric authentication types.

### Evaluating authentication policies

- [`evaluatePolicy(_:localizedReason:reply:)`](lacontext/evaluatepolicy(__localizedreason_reply_)~b3f4d8.md) — Evaluates the specified policy.
- [`evaluatedPolicyDomainState`](lacontext/evaluatedpolicydomainstate.md) — The current state of the evaluated policy domain. *(deprecated)*
- [`maxBiometryFailures`](lacontext/maxbiometryfailures.md) — The number of biometric authentication failures after which the context falls back to another mechanism. *(deprecated)*

### Evaluating access controls

- [`evaluateAccessControl(_:operation:localizedReason:reply:)`](lacontext/evaluateaccesscontrol(__operation_localizedreason_reply_)~17dcde.md) — Evaluates an access control for a given operation.
- [`LAAccessControlOperation`](laaccesscontroloperation.md) — Operations to be evaluated for access control.
- [`interactionNotAllowed`](lacontext/interactionnotallowed.md) — A Boolean value indicating whether authentication can be interactive.

### Customizing authentication prompts

- [`localizedReason`](lacontext/localizedreason.md) — The localized explanation for authentication shown in the dialog presented to the user.
- [`localizedFallbackTitle`](lacontext/localizedfallbacktitle.md) — The localized title for the fallback button in the dialog presented to the user during authentication.
- [`localizedCancelTitle`](lacontext/localizedcanceltitle.md) — The localized title for the cancel button in the dialog presented to the user during authentication.

### Reusing device unlock state

- [`touchIDAuthenticationAllowableReuseDuration`](lacontext/touchidauthenticationallowablereuseduration.md) — The duration for which Touch ID authentication reuse is allowable.
- [`LATouchIDAuthenticationMaximumAllowableReuseDuration`](latouchidauthenticationmaximumallowablereuseduration.md) — The maximum allowable reuse duration.

### Managing credentials

- [`setCredential(_:type:)`](lacontext/setcredential(__type_)~aac08c.md) — Sets an application-provided credential to be used when evaluating authentication.
- [`isCredentialSet(_:)`](lacontext/iscredentialset(__)~820a91.md) — Returns a Boolean value indicating whether the specified credential type is set.
- [`LACredentialType`](lacredentialtype.md) — The types of credentials to be used for authentication.

### Invalidating the authentication context

- [`invalidate()`](lacontext/invalidate().md) — Invalidates the authentication context.

### Instance Properties

- [`domainState`](lacontext/domainstate.md) — Contains authentication domain state.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.
- [`ObservableObject`](../combine/observableobject.md) — A type of object with a publisher that emits before the object has changed.

## See Also

### Authentication and access

- [`LARight`](laright.md) — A grouped set of requirements that gate access to a resource or operation.
- [`LARight.State`](laright/state-swift.enum.md) — The possible states for a right during authorization.
