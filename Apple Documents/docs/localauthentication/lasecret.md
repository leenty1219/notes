---
title: "LASecret"
path: /documentation/localauthentication/lasecret
url: https://developer.apple.com/documentation/localauthentication/lasecret
kind: class
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# LASecret

*Class*

Data that’s protected by a persisted right.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class LASecret
```

## Overview

You create [`LASecret`](lasecret.md) instances when you store an [`LAPersistedRight`](lapersistedright.md); you can’t create them directly.

## Topics

### Loading secret data

- [`loadData(completion:)`](lasecret/loaddata(completion_)~76f6f7.md) — Retrieves data stored in a secret.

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

### Persistence

- [`LARightStore`](larightstore.md) — A container for data protected by a right.
- [`LAPersistedRight`](lapersistedright.md) — A right that gates access to a key and a secret.
