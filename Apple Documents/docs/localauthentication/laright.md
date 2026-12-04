---
title: "LARight"
path: /documentation/localauthentication/laright
url: https://developer.apple.com/documentation/localauthentication/laright
kind: class
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# LARight

*Class*

A grouped set of requirements that gate access to a resource or operation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class LARight
```

## Overview

Use [`LARight`](laright.md) instances to protect access to portions of your app that may contain sensitive information. By default, [`LARight`](laright.md) instances require people to authenticate with Face ID, Touch ID, Apple Watch, or the device passcode. The following creates an [`LARight`](laright.md) with the default authentication requirements:

```swift
let loginRight = LARight()
    
func login() async throws {
    try await loginRight.authorize(localizedReason: "Access sandcastle competition designs")
}

func logout() async {
    await loginRight.deauthorize()
}
```

## Topics

### Authorizing a right

- [`init()`](laright/init().md) — Creates a right using the default authorization requirements.
- [`init(requirement:)`](laright/init(requirement_)~87e2ff.md) — Creates a right with the authentication requirements you supply.
- [`tag`](laright/tag.md) — An integer you use to identify a right.
- [`authorize(localizedReason:completion:)`](laright/authorize(localizedreason_completion_)~9da47d.md) — Performs an authorization on the right.
- [`authorize(localizedReason:in:completion:)`](laright/authorize(localizedreason_in_completion_)~32b34b.md) — Performs an authorization on the right with a window context you supply.

### Deauthorizing a right

- [`deauthorize(completion:)`](laright/deauthorize(completion_)~6b907c.md) — Invalidates a previously authorized right.

### Monitoring authorization status

- [`checkCanAuthorize(completion:)`](laright/checkcanauthorize(completion_)~1adb71.md) — Checks whether the right has permission to perform authorization.
- [`state`](laright/state-swift.property.md) — The current authorization state for a right.
- [`LARight.State`](laright/state-swift.enum.md) — The possible states for a right during authorization.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`LAPersistedRight`](lapersistedright.md) — A right that gates access to a key and a secret.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Authentication and access

- [`LARight.State`](laright/state-swift.enum.md) — The possible states for a right during authorization.
- [`LAContext`](lacontext.md) — A mechanism for evaluating authentication policies and access controls.
